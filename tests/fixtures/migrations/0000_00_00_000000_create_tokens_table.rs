use laracrust_meta_model::Customization;
use laravel::db::Transaction;

use crate::common::Token;

/// Creates the `tokens` table the way a package would, honoring the application's customization.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let customization = Customization::<Token>::current();

    tx.schema()
        .create("tokens", |table| {
            table.id();
            customization.add_morphs(table, "owner");
            customization.add_nullable_morphs(table, "creator");
            table.string("name");
            customization.add_columns(table);
        })
        .await?;

    customization.run_after_up().await
}
