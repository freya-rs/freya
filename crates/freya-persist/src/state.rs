use freya_core::prelude::WritableUtils;

use crate::{
    Persist,
    PersistenceError,
    PersistenceFormat,
    PersistenceTransport,
};

pub trait PersistStateExt<Value: 'static> {
    type TransportError: std::error::Error + 'static;
    type FormatError: std::error::Error + 'static;

    /// Replace and notify state with stored data, or defaults when storage is missing.
    /// Returns whether data existed in storage.
    fn reload_state(
        &self,
        state: &mut impl WritableUtils<Value>,
    ) -> Result<bool, PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Value: Default;

    /// Save state without subscribing to its changes.
    fn save_state(
        &self,
        state: &impl WritableUtils<Value>,
    ) -> Result<(), PersistenceError<Self::TransportError, Self::FormatError>>;
}

impl<Value: 'static, Transport, Format> PersistStateExt<Value> for Persist<Transport, Format>
where
    Transport: PersistenceTransport,
    Format: PersistenceFormat<Value>,
{
    type TransportError = Transport::Error;
    type FormatError = Format::Error;

    fn reload_state(
        &self,
        state: &mut impl WritableUtils<Value>,
    ) -> Result<bool, PersistenceError<Self::TransportError, Self::FormatError>>
    where
        Value: Default,
    {
        let value = self.load()?;
        let existed = value.is_some();
        state.set(value.unwrap_or_default());
        Ok(existed)
    }

    fn save_state(
        &self,
        state: &impl WritableUtils<Value>,
    ) -> Result<(), PersistenceError<Self::TransportError, Self::FormatError>> {
        self.save(&*state.peek_state())
    }
}
