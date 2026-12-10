# Meta Model

[![Latest Version on crates.io](https://img.shields.io/crates/v/laracrust-meta-model.svg)](https://crates.io/crates/laracrust-meta-model)
[![Documentation](https://docs.rs/laracrust-meta-model/badge.svg)](https://docs.rs/laracrust-meta-model)
[![Latest stable test run](https://github.com/Laracrust/MetaModel/workflows/Tests/badge.svg)](https://github.com/Laracrust/MetaModel/actions)
[![Codecov coverage](https://codecov.io/gh/Laracrust/MetaModel/graph/badge.svg)](https://codecov.io/gh/Laracrust/MetaModel)

Let developers customize the migrations of your Laravel Rust package.

```rust
use laracrust_meta_model::{Customization, MorphKey};

// In the application:
config.set(Customization::<Token>::default().with_morph(MorphKey::Uuid));
```

## Keep this package free

[![](.github/assets/support.png)](https://github.com/sponsors/DarkGhostHunter)

Your support allows me to keep this package free, up-to-date and maintainable. Alternatively, you can **spread the word on social media**.

## Requirements

* Rust 1.99 or later (edition 2024)
* Laravel Rust 0.3 (`laravel-rust`)

## Installation

Fire up Cargo and require it into your package:

```bash
cargo add laracrust-meta-model
```

This crate has no service provider: there is nothing to register in `with_providers`.

### Cargo features

Laravel Rust needs a database driver to compile its `database` feature. Enable the same driver your application uses:

| Feature | Default | Enables |
|---|---|---|
| `sqlite` | Yes | `laravel-rust/database-sqlite` |
| `postgres` | No | `laravel-rust/database-postgres` |
| `mysql` | No | `laravel-rust/database-mysql` (MySQL and MariaDB) |

```bash
cargo add laracrust-meta-model --no-default-features --features postgres
```

### How this works

A `Customization<M>` is stored in the application configuration, keyed by the marker type `M`. The package migration reads it with `Customization::<M>::current()`, which returns the default when the application set nothing. Each package picks its own marker, so two packages never share a customization.

`M` must be `'static`. It is only a marker: normally the package model, but any type works.

## For package authors

Read the customization inside your migration and apply it where the table is defined:

```rust
use laracrust_meta_model::Customization;
use laravel::db::Transaction;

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
```

| Method | What it does |
|---|---|
| `current()` | Returns the customization the application set, or the default. Call it inside the migration, where the application exists. |
| `morph()` | Returns the `MorphKey` in use. |
| `add_morphs(table, name)` | Adds `{name}_type` and `{name}_id` with the customized key type. |
| `add_nullable_morphs(table, name)` | The same, but nullable. |
| `add_columns(table)` | Adds the extra columns the application defined. Call it last. |
| `run_after_up()` | Runs the application callbacks, in order, once the table exists. The first error stops the rest. |

The callbacks run inside the migration transaction, so queries they make share it.

Optionally, set the default from your service provider so it is visible in the configuration. Providers run before the application `with_config`, so the application always wins:

```rust
fn config(&self, config: &mut Config) {
    config.set(Customization::<Token>::default());
}
```

The package works without this: `current()` falls back to the default by itself.

## For application developers

Customize the migration of a package in `with_config`, before the migrations run:

```rust
use laracrust_meta_model::{Customization, MorphKey};
use laravel::Application;
use laracrust_tokens::Token;

Application::configure().with_config(|config, _| {
    config.set(
        Customization::<Token>::default()
            .with_morph(MorphKey::Uuid)
            .with_columns(|table| {
                table.string("note").nullable();
            })
            .with_after_up(|| async {
                // Runs after the table was created.
                Ok(())
            }),
    );
});
```

* `with_morph(MorphKey)` changes the morph key type to `Numeric` (default), `Uuid` or `Ulid`.
* `with_columns(|table| ..)` adds columns. Callbacks accumulate and run in the order added.
* `with_after_up(|| async { .. })` runs an async callback after the table is created. Callbacks accumulate and run in the order added.

The marker type `M` is whatever the package documents, normally its model. Customizing after the migration ran has no effect.

## Differences from the PHP package

| PHP feature | Rust port | Reason |
|---|---|---|
| `HasCustomization` model overrides: table, connection, casts, fillable, hidden | Not ported | `Model::META` is a compile-time constant, so a model cannot change at runtime. |
| `beforeDown` and `down` callbacks | Not ported | Laravel Rust migrations are forward-only. |
| Custom table name in the migration | Not ported | The model could not follow the new name. |
| Replacing or skipping a package migration | Not ported | `Migrations` only has `add`. |
| Customization set from a trait on the model | `Customization<M>` set with `config.set` in `with_config` | The configuration is per application, so there is no global registry shared between applications. |

## Laravel Boost

This package includes Laravel Boost AI Guidelines for your agents:

* `resources/boost/guidelines/core.md`

> [!NOTE]
>
> `laravel-rust` 0.3 does not yet include a package Boost consumer command (equivalent to `php artisan boost:update`). These files are pickup-ready for when framework support lands, and are usable directly by AI coding agents reading this repository today.

## Security

If you discover any security-related issues, please email darkghosthunter@gmail.com instead of using the issue tracker.

# License

This specific package version is licensed under the terms of the [MIT License](LICENSE), at the time of publishing.

[Laravel](https://laravel.com) is a Trademark of [Taylor Otwell](https://github.com/TaylorOtwell/). Copyright © 2011–2026 Laravel LLC.
