mod common;

use laravel::db;

/// Returns the declared SQL type of a column of the `tokens` table, empty when it doesn't exist.
async fn column_type(name: &str) -> laravel::Result<String> {
    let found = db::query!("SELECT type FROM pragma_table_info('tokens') WHERE name = {name}")
        .scalar::<String>()
        .await?;

    Ok(found.unwrap_or_default())
}

/// Returns whether a column of the `tokens` table accepts `NULL`.
async fn is_nullable(name: &str) -> laravel::Result<bool> {
    let not_null =
        db::query!("SELECT \"notnull\" FROM pragma_table_info('tokens') WHERE name = {name}")
            .scalar::<i64>()
            .await?;

    Ok(not_null == Some(0))
}

#[laravel::test(app = common::create)]
async fn creates_numeric_morphs_when_nothing_is_customized() -> laravel::Result<()> {
    assert_eq!(column_type("owner_id").await?, "INTEGER");
    assert_eq!(column_type("creator_id").await?, "INTEGER");
    assert!(!column_type("owner_type").await?.is_empty());
    assert!(column_type("note").await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn creates_the_nullable_morph_as_nullable() -> laravel::Result<()> {
    assert!(!is_nullable("owner_id").await?);
    assert!(is_nullable("creator_id").await?);
    assert!(is_nullable("creator_type").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn runs_no_callback_when_nothing_is_customized() -> laravel::Result<()> {
    let tokens = db::query!("SELECT COUNT(*) FROM tokens")
        .scalar::<i64>()
        .await?;

    assert_eq!(tokens, Some(0));

    Ok(())
}

#[laravel::test(app = common::create_with_uuid_and_column)]
async fn creates_uuid_morphs_and_the_extra_column() -> laravel::Result<()> {
    assert_ne!(column_type("owner_id").await?, "INTEGER");
    assert!(!column_type("owner_id").await?.is_empty());
    assert_ne!(column_type("creator_id").await?, "INTEGER");
    assert!(is_nullable("creator_id").await?);
    assert!(!column_type("note").await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create_with_callback)]
async fn creates_ulid_morphs_and_runs_the_after_up_callback() -> laravel::Result<()> {
    assert_ne!(column_type("owner_id").await?, "INTEGER");

    let name = db::query!("SELECT name FROM tokens WHERE owner_id = 'seeded'")
        .scalar::<String>()
        .await?;

    assert_eq!(name.as_deref(), Some("from callback"));

    Ok(())
}
