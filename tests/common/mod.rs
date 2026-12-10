//! Shared test applications for the `laracrust-meta-model` suites.

use laracrust_meta_model::{Customization, MorphKey};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

laravel::db::migrations!(fn migrations = "tests/fixtures/migrations");

/// Marker of the customization the fixture migration reads, like a package model would be.
pub struct Token;

/// Returns a test application builder: in-memory SQLite and the fixture package migration.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("DB_MAX_CONNECTIONS", "1"),
        ])
        .with_migrations(migrations())
        .refresh_database()
}

/// Builds the default test application, where the application customizes nothing.
pub fn create() -> Application {
    configure().create()
}

/// Builds a test application with UUID morphs and one extra column.
pub fn create_with_uuid_and_column() -> Application {
    configure()
        .with_config(|config, _| {
            config.set(
                Customization::<Token>::default()
                    .with_morph(MorphKey::Uuid)
                    .with_columns(|table| {
                        table.string("note").nullable();
                    }),
            );
        })
        .create()
}

/// Builds a test application with ULID morphs and an after-up callback that inserts a row.
pub fn create_with_callback() -> Application {
    configure()
        .with_config(|config, _| {
            config.set(
                Customization::<Token>::default()
                    .with_morph(MorphKey::Ulid)
                    .with_after_up(|| async {
                        laravel::db::query!(
                            "INSERT INTO tokens (owner_type, owner_id, name) VALUES ('seed', 'seeded', 'from callback')"
                        )
                        .insert()
                        .await?;

                        Ok(())
                    }),
            );
        })
        .create()
}
