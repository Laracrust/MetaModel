//! Let developers customize the migrations of your Laravel Rust package.
//!
//! A package migration reads a [`Customization`] keyed by a marker type, usually the package
//! model. The application sets it in its configuration to change the morph key type, add columns,
//! or run a callback once the table exists.
//!
//! ```no_run
//! use laracrust_meta_model::{Customization, MorphKey};
//! use laravel::Application;
//!
//! struct Token;
//!
//! Application::configure().with_config(|config, _| {
//!     config.set(Customization::<Token>::default().with_morph(MorphKey::Uuid));
//! });
//! ```

pub mod customization;

pub use customization::{Customization, MorphKey};
