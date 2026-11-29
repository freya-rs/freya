use crate::{
    Migration,
    PersistenceError,
    PersistenceFormat,
    PersistenceMigrationError,
    PersistenceTransport,
};

#[derive(Clone)]
pub struct Persist<Transport, Format> {
    transport: Transport,
    format: Format,
}

impl<Transport: PersistenceTransport, Format> Persist<Transport, Format> {
    pub fn new(transport: Transport, format: Format) -> Self {
        Self { transport, format }
    }

    /// Load a value, returning `None` only when the transport has no persisted data.
    pub fn load<T>(&self) -> Result<Option<T>, PersistenceError<Transport::Error, Format::Error>>
    where
        Format: PersistenceFormat<T>,
    {
        self.transport
            .load()
            .map_err(PersistenceError::Transport)?
            .map(|bytes| self.format.decode(&bytes).map_err(PersistenceError::Format))
            .transpose()
    }

    /// Check and migrate fresh data in a transport transaction, saving only `Migration::Changed` results.
    /// Decoding and encoding must succeed before storage is replaced.
    pub fn load_migrated<T, MigrationError: std::error::Error + 'static>(
        &self,
        migrate: impl FnOnce(Format::Raw) -> Result<Migration<Format::Raw>, MigrationError>,
    ) -> Result<Option<T>, PersistenceMigrationError<Transport::Error, Format::Error, MigrationError>>
    where
        Format: PersistenceFormat<T>,
    {
        self.transport
            .transaction(|transport| {
                let Some(bytes) = transport.load().map_err(PersistenceError::Transport)? else {
                    return Ok(None);
                };

                let raw = self
                    .format
                    .decode_raw(&bytes)
                    .map_err(PersistenceError::Format)?;
                let (raw, changed) =
                    match migrate(raw).map_err(PersistenceMigrationError::Migration)? {
                        Migration::Unchanged(raw) => (raw, false),
                        Migration::Changed(raw) => (raw, true),
                    };

                let value = self
                    .format
                    .decode_value(raw)
                    .map_err(PersistenceError::Format)?;

                if changed {
                    let bytes = self
                        .format
                        .encode(&value)
                        .map_err(PersistenceError::Format)?;
                    transport
                        .save(&bytes)
                        .map_err(PersistenceError::Transport)?;
                }

                Ok(Some(value))
            })
            .map_err(PersistenceError::Transport)?
    }

    /// Encode and save a value without requiring reactive state.
    pub fn save<T>(
        &self,
        value: &T,
    ) -> Result<(), PersistenceError<Transport::Error, Format::Error>>
    where
        Format: PersistenceFormat<T>,
    {
        let bytes = self
            .format
            .encode(value)
            .map_err(PersistenceError::Format)?;

        self.transport
            .save(&bytes)
            .map_err(PersistenceError::Transport)
    }
}
