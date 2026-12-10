//! What an application changes in the migration of a package model.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use laravel::db::schema::Blueprint;

/// Callback that adds columns to the table being created.
type ColumnsCallback = Arc<dyn Fn(&mut Blueprint) + Send + Sync>;

/// Callback that runs after the table was created.
type AfterUpCallback =
    Arc<dyn Fn() -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>> + Send + Sync>;

/// Key type of a polymorphic relation column pair.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MorphKey {
    /// Unsigned big integer keys, like `table.id()`.
    #[default]
    Numeric,
    /// UUID keys.
    Uuid,
    /// ULID keys.
    Ulid,
}

/// What an application changes in the migration of the package model `M`.
///
/// `M` is only a marker that tells customizations apart: any `'static` type the package picks,
/// normally its model. The package sets the default in its provider `config`, the application
/// replaces it in `with_config`, and the migration reads it with [`Customization::current`].
pub struct Customization<M: 'static> {
    morph: MorphKey,
    columns: Vec<ColumnsCallback>,
    after_up: Vec<AfterUpCallback>,
    // `fn() -> M` keeps the struct `Send + Sync` whatever the marker is.
    marker: PhantomData<fn() -> M>,
}

impl<M: 'static> Default for Customization<M> {
    /// Returns numeric morphs, no extra columns and no callbacks.
    fn default() -> Self {
        Self {
            morph: MorphKey::default(),
            columns: Vec::new(),
            after_up: Vec::new(),
            marker: PhantomData,
        }
    }
}

impl<M: 'static> Clone for Customization<M> {
    /// Copies the customization; callbacks are shared, not duplicated.
    fn clone(&self) -> Self {
        Self {
            morph: self.morph,
            columns: self.columns.clone(),
            after_up: self.after_up.clone(),
            marker: PhantomData,
        }
    }
}

impl<M: 'static> Customization<M> {
    /// Sets the key type of the morph columns the migration creates.
    #[must_use]
    pub fn with_morph(mut self, key: MorphKey) -> Self {
        self.morph = key;
        self
    }

    /// Adds a callback that defines extra columns on the table.
    ///
    /// Callbacks accumulate and run in the order they were added, after the package columns.
    #[must_use]
    pub fn with_columns(
        mut self,
        columns: impl Fn(&mut Blueprint) + Send + Sync + 'static,
    ) -> Self {
        self.columns.push(Arc::new(columns));
        self
    }

    /// Adds an async callback that runs once the table was created.
    ///
    /// It runs inside the migration, so queries it makes share the migration transaction.
    /// Callbacks accumulate and run in the order they were added.
    #[must_use]
    pub fn with_after_up<F, Fut>(mut self, callback: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        self.after_up.push(Arc::new(move || Box::pin(callback())));
        self
    }

    /// Reads the customization the application set in its configuration, or the default.
    ///
    /// It needs the application context, so call it inside the migration.
    #[must_use]
    pub fn current() -> Self {
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }

    /// Returns the key type of the morph columns.
    #[must_use]
    pub fn morph(&self) -> MorphKey {
        self.morph
    }

    /// Adds the `{name}_type` and `{name}_id` columns with the customized key type.
    pub fn add_morphs(&self, table: &mut Blueprint, name: &str) {
        match self.morph {
            MorphKey::Numeric => table.morphs(name),
            MorphKey::Uuid => table.uuid_morphs(name),
            MorphKey::Ulid => table.ulid_morphs(name),
        }
    }

    /// Adds the same columns as [`add_morphs`](Self::add_morphs), but nullable.
    pub fn add_nullable_morphs(&self, table: &mut Blueprint, name: &str) {
        match self.morph {
            MorphKey::Numeric => table.nullable_morphs(name),
            MorphKey::Uuid => table.nullable_uuid_morphs(name),
            MorphKey::Ulid => table.nullable_ulid_morphs(name),
        }
    }

    /// Adds the extra columns the application defined to the table.
    pub fn add_columns(&self, table: &mut Blueprint) {
        for columns in &self.columns {
            columns(table);
        }
    }

    /// Runs the after-up callbacks in order.
    ///
    /// # Errors
    ///
    /// Returns the first error a callback returns; later callbacks do not run.
    pub async fn run_after_up(&self) -> laravel::Result<()> {
        for callback in &self.after_up {
            callback().await?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Marker;

    #[test]
    fn morph_key_defaults_to_numeric() {
        assert_eq!(MorphKey::default(), MorphKey::Numeric);
    }

    #[test]
    fn default_customization_has_numeric_morphs() {
        assert_eq!(
            Customization::<Marker>::default().morph(),
            MorphKey::Numeric
        );
    }

    #[test]
    fn with_morph_sets_the_key_and_clone_keeps_it() {
        let customization = Customization::<Marker>::default().with_morph(MorphKey::Ulid);

        assert_eq!(customization.clone().morph(), MorphKey::Ulid);
    }

    #[laravel::test]
    async fn after_up_callbacks_run_in_order_and_stop_at_the_first_error() {
        use std::sync::Mutex;

        let log = Arc::new(Mutex::new(Vec::new()));
        let (first, second) = (log.clone(), log.clone());

        let customization = Customization::<Marker>::default()
            .with_after_up(move || {
                let log = first.clone();
                async move {
                    log.lock().unwrap().push(1);
                    Ok(())
                }
            })
            .with_after_up(move || {
                let log = second.clone();
                async move {
                    log.lock().unwrap().push(2);
                    Err(laravel::Error::msg("stop"))
                }
            })
            .with_after_up(|| async { unreachable!("an earlier callback failed") });

        assert!(customization.run_after_up().await.is_err());
        assert_eq!(*log.lock().unwrap(), vec![1, 2]);
    }
}
