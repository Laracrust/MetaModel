# Meta Model

- Use `laracrust_meta_model` to let applications customize the migration of a package model: morph key type, extra columns, and a callback after the table is created. There is no service provider to register.
- Package side: inside the migration call `Customization::<M>::current()`, then `add_morphs` / `add_nullable_morphs` instead of `table.morphs(..)`, `add_columns(table)` inside the table closure, and `run_after_up().await` after the table is created.
- `M` is a `'static` marker type, normally the package model. The customization is keyed by it, so each package picks its own.
- Application side: `config.set(Customization::<M>::default().with_morph(MorphKey::Uuid).with_columns(|table| ..).with_after_up(|| async { Ok(()) }))` in `with_config`. Builders accumulate callbacks in order.
- A package provider may `config.set(Customization::<M>::default())` in `config` to expose the default, but `current()` already falls back to it.
- Do not try to customize the model table, connection or casts: `Model::META` is `const`. Migrations are forward-only: there is no `down` callback.
