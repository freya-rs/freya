use freya_radio::prelude::{
    RadioChannel,
    RadioStation,
};

use crate::{
    Migration,
    Persist,
    PersistenceError,
    PersistenceFormat,
    PersistenceMigrationError,
    PersistenceTransport,
};

pub trait PersistRadioExt<Stored> {
    type TransportError: std::error::Error + 'static;
    type FormatError: std::error::Error + 'static;
    type Raw;

    /// Save selected state without subscribing or notifying channels.
    fn save_radio<Value, Channel>(
        &self,
        station: RadioStation<Value, Channel>,
        to: impl FnOnce(&Value) -> &Stored,
    ) -> Result<(), PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Channel: RadioChannel<Value>;

    /// Merge stored data or defaults when storage is missing, returning the channel selected by `from`.
    /// Returns `None` when `from` chooses silence.
    fn reload_radio<Value, Channel>(
        &self,
        station: RadioStation<Value, Channel>,
        from: impl FnOnce(&mut Value, Stored) -> Option<Channel>,
    ) -> Result<Option<Channel>, PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Channel: RadioChannel<Value>,
        Stored: Default;

    /// Migrate and save changed data before merging, using defaults when storage is missing.
    fn reload_radio_migrated<Value, Channel, MigrationError>(
        &self,
        station: RadioStation<Value, Channel>,
        from: impl FnOnce(&mut Value, Stored) -> Option<Channel>,
        migrate: impl FnOnce(Self::Raw) -> Result<Migration<Self::Raw>, MigrationError>,
    ) -> Result<
        Option<Channel>,
        PersistenceMigrationError<Self::TransportError, Self::FormatError, MigrationError>,
    >
    where
        Channel: RadioChannel<Value>,
        Stored: Default,
        MigrationError: std::error::Error + 'static;
}

impl<Stored, Transport, Format> PersistRadioExt<Stored> for Persist<Transport, Format>
where
    Transport: PersistenceTransport,
    Format: PersistenceFormat<Stored>,
{
    type TransportError = Transport::Error;
    type FormatError = Format::Error;
    type Raw = Format::Raw;

    fn save_radio<Value, Channel>(
        &self,
        station: RadioStation<Value, Channel>,
        to: impl FnOnce(&Value) -> &Stored,
    ) -> Result<(), PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Channel: RadioChannel<Value>,
    {
        let value = station.peek();
        self.save(to(&value))
    }

    fn reload_radio<Value, Channel>(
        &self,
        mut station: RadioStation<Value, Channel>,
        from: impl FnOnce(&mut Value, Stored) -> Option<Channel>,
    ) -> Result<Option<Channel>, PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Channel: RadioChannel<Value>,
        Stored: Default,
    {
        let stored = self.load()?.unwrap_or_default();

        Ok(station.write_with_channel(|value| from(value, stored)))
    }

    fn reload_radio_migrated<Value, Channel, MigrationError>(
        &self,
        mut station: RadioStation<Value, Channel>,
        from: impl FnOnce(&mut Value, Stored) -> Option<Channel>,
        migrate: impl FnOnce(Self::Raw) -> Result<Migration<Self::Raw>, MigrationError>,
    ) -> Result<
        Option<Channel>,
        PersistenceMigrationError<Self::TransportError, Self::FormatError, MigrationError>,
    >
    where
        Channel: RadioChannel<Value>,
        Stored: Default,
        MigrationError: std::error::Error + 'static,
    {
        let stored = self.load_migrated(migrate)?.unwrap_or_default();

        Ok(station.write_with_channel(|value| from(value, stored)))
    }
}
