pub trait PersistenceTransport {
    type Error: std::error::Error + 'static;

    /// Return `None` when no persisted data exists.
    fn load(&self) -> Result<Option<Vec<u8>>, Self::Error>;

    /// Replace the stored data.
    fn save(&self, bytes: &[u8]) -> Result<(), Self::Error>;

    /// Run storage operations under a backend-defined lock without rollback.
    /// The default implementation does not lock.
    fn transaction<Output>(
        &self,
        operation: impl FnOnce(&dyn PersistenceTransport<Error = Self::Error>) -> Output,
    ) -> Result<Output, Self::Error>
    where
        Self: Sized,
    {
        Ok(operation(self))
    }
}
