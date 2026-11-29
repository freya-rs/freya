//! Synchronous state persistence with pluggable storage and encoding.
//!
//! [`Persist`] combines a [`PersistenceTransport`] for bytes with a [`PersistenceFormat`]
//! for values. Custom transports and formats work without filesystem access or Serde.
//!
//! # Features
//!
//! No features are enabled by default. Freya exposes them as `persist-*` through `freya::persist`.
//!
//! - `fs`: `PersistLocal` stores files at an explicit path or in the OS config directory.
//! - `json`: `PersistJson` encodes types implementing Serde's serialize and deserialize traits.
//! - `fs-watch`: file change notifications, including creation, removal and atomic replacement.
//! - `radio`: save selected Radio state and merge reloads with channel notifications.
//!
//! # Save and load
//!
//! ```rust,no_run
//! # #[cfg(all(feature = "fs", feature = "json"))]
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     use freya_persist::prelude::*;
//!
//!     #[derive(Default, serde::Deserialize, serde::Serialize)]
//!     struct Settings {
//!         dark_mode: bool,
//!     }
//!
//!     let persisted = Persist::new(
//!         PersistLocal::for_app("my-app", "settings.json")?,
//!         PersistJson,
//!     );
//!     let mut settings: Settings = persisted.load()?.unwrap_or_default();
//!     settings.dark_mode = true;
//!     persisted.save(&settings)?;
//!     Ok(())
//! }
//! # #[cfg(not(all(feature = "fs", feature = "json")))]
//! # fn main() {}
//! ```
//!
//! `load` and `load_migrated` return `None` for missing data. Storage and decoding failures return errors.
//! Local writes create parent directories and atomically replace files. Use `PersistLocal::new` for custom paths.
//!
//! [`PersistStateExt`] adds `save_state(&state)` and `reload_state(&mut state)` for `State<T>` and `Writable<T>`.
//! Reloading missing data replaces the state with its default without writing to storage.
//!
//! `load_migrated` checks raw data inside a transport transaction. Return [`Migration::Changed`] to validate and save it.
//! Return [`Migration::Unchanged`] for current data to avoid rewriting. Missing data is not migrated or saved.
//!
//! # Radio and file watching
//!
//! With `radio`, `PersistRadioExt::save_radio(station, to)` borrows selected data through `to`.
//! `reload_radio(station, from)` merges decoded data and returns the channel selected by `from`, or `None` for silence.
//!
//! Missing data passes `Stored::default()` to `from`, resetting persisted fields without writing to storage.
//! Failed loads leave state unchanged. `reload_radio_migrated` migrates existing data and uses defaults for missing data.
//!
//! Pass the station and mapper on each call. Different files can save different parts of the same station.
//!
//! Change state through Radio. For autosaving, subscribe an effect to a dedicated save channel with `read_channel`.
//! Use `derive_channel` to notify UI subscribers on reload without triggering another save.
//!
//! `PersistLocal::watch` coalesces pending file notifications without loading data.
//! Receive events and reload explicitly. Dropping the watcher stops watching.
//!
//! Local migrations and saves share a persistent sibling `.lock` file. Migration reads occur after acquiring the lock.
//! Lock waits block the caller. Locks are advisory, so other writers must cooperate. Custom transports define their own transactions.
//!
//! Examples: [application-wide persistence](https://github.com/marc2332/freya/blob/main/examples/state_persisted.rs)
//! and [per-window persistence](https://github.com/marc2332/freya/blob/main/examples/state_persisted_per_window.rs).

mod error;
mod format;
mod migration;
mod persist;
mod state;
mod transport;

pub mod prelude {
    #[cfg(feature = "json")]
    pub use crate::PersistJson;
    #[cfg(feature = "fs")]
    pub use crate::PersistLocal;
    #[cfg(feature = "fs-watch")]
    pub use crate::PersistLocalWatcher;
    #[cfg(feature = "radio")]
    pub use crate::PersistRadioExt;
    pub use crate::{
        Migration,
        Persist,
        PersistStateExt,
        PersistenceError,
        PersistenceFormat,
        PersistenceMigrationError,
        PersistenceTransport,
    };
}

pub use crate::{
    error::{
        PersistenceError,
        PersistenceMigrationError,
    },
    format::PersistenceFormat,
    migration::Migration,
    persist::Persist,
    state::PersistStateExt,
    transport::PersistenceTransport,
};

#[cfg(feature = "fs")]
mod fs;
#[cfg(feature = "fs")]
pub use crate::fs::PersistLocal;

#[cfg(feature = "json")]
mod json;
#[cfg(feature = "json")]
pub use crate::json::PersistJson;

#[cfg(feature = "radio")]
mod radio;
#[cfg(feature = "radio")]
pub use crate::radio::PersistRadioExt;

#[cfg(feature = "fs-watch")]
mod watch;
#[cfg(feature = "fs-watch")]
pub use crate::watch::PersistLocalWatcher;
