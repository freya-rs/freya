use std::{
    fs,
    io::{
        self,
        Write,
    },
    path::{
        Component,
        Path,
        PathBuf,
    },
};

use crate::PersistenceTransport;

#[derive(Clone, Debug)]
pub struct PersistLocal {
    path: PathBuf,
}

impl PersistLocal {
    /// Use an explicit path, including project-specific state files.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Use `<OS config directory>/<app name>/<file name>`.
    pub fn for_app(app_name: &str, file_name: &str) -> io::Result<Self> {
        for name in [app_name, file_name] {
            let mut components = Path::new(name).components();
            if !matches!(components.next(), Some(Component::Normal(_)))
                || components.next().is_some()
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "application and file names must be single path components",
                ));
            }
        }

        let directory = dirs::config_dir().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "OS config directory is unavailable",
            )
        })?;

        Ok(Self::new(directory.join(app_name).join(file_name)))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> io::Result<fs::File> {
        let file_name = self.path.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "locking requires a file path")
        })?;
        let parent = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let mut lock_name = file_name.to_os_string();
        lock_name.push(".lock");

        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(parent.join(lock_name))?;
        lock.lock()?;

        Ok(lock)
    }
}

impl PersistenceTransport for PersistLocal {
    type Error = io::Error;

    fn load(&self) -> io::Result<Option<Vec<u8>>> {
        match fs::read(&self.path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn save(&self, bytes: &[u8]) -> io::Result<()> {
        self.transaction(|transport| transport.save(bytes))?
    }

    /// Hold an exclusive advisory lock on a persistent sibling `.lock` file.
    /// Waiting is synchronous, and other writers must use the same lock.
    fn transaction<Output>(
        &self,
        operation: impl FnOnce(&dyn PersistenceTransport<Error = Self::Error>) -> Output,
    ) -> io::Result<Output> {
        let _lock = self.lock()?;
        Ok(operation(&LocalTransaction { local: self }))
    }
}

struct LocalTransaction<'a> {
    local: &'a PersistLocal,
}

impl PersistenceTransport for LocalTransaction<'_> {
    type Error = io::Error;

    fn load(&self) -> io::Result<Option<Vec<u8>>> {
        self.local.load()
    }

    fn save(&self, bytes: &[u8]) -> io::Result<()> {
        let parent = self
            .local
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));

        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        file.persist(&self.local.path)
            .map_err(|error| error.error)?;

        Ok(())
    }
}
