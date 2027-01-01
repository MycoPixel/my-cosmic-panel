use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

#[derive(Debug, PartialEq, Eq)]
pub enum AcquireError {
    AlreadyRunning,
    Io(String),
}

impl std::fmt::Display for AcquireError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyRunning => {
                write!(formatter, "a standalone instance is already running")
            }
            Self::Io(message) => formatter.write_str(message),
        }
    }
}

/// Holds an advisory lock for as long as the standalone runtime is alive.
/// The lock is released by the operating system when the process exits.
pub struct InstanceLock {
    _file: File,
}

impl InstanceLock {
    pub fn acquire() -> Result<Self, AcquireError> {
        let directory = runtime_directory()?;
        std::fs::create_dir_all(&directory).map_err(|error| {
            AcquireError::Io(format!(
                "could not create runtime directory {}: {error}",
                directory.display()
            ))
        })?;
        Self::acquire_at(&directory.join("instance.lock"))
    }

    fn acquire_at(path: &Path) -> Result<Self, AcquireError> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(path).map_err(|error| {
            AcquireError::Io(format!(
                "could not open instance lock {}: {error}",
                path.display()
            ))
        })?;

        #[cfg(unix)]
        {
            // flock locks the open file description, not a PID marker. It is
            // released automatically on process exit and cannot be left stale.
            let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if result != 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::EWOULDBLOCK) {
                    return Err(AcquireError::AlreadyRunning);
                }
                return Err(AcquireError::Io(format!(
                    "could not lock {}: {error}",
                    path.display()
                )));
            }
        }

        file.set_len(0).map_err(|error| {
            AcquireError::Io(format!("could not reset {}: {error}", path.display()))
        })?;
        writeln!(file, "{}", std::process::id()).map_err(|error| {
            AcquireError::Io(format!(
                "could not record lock owner in {}: {error}",
                path.display()
            ))
        })?;
        file.sync_all().map_err(|error| {
            AcquireError::Io(format!("could not sync {}: {error}", path.display()))
        })?;

        Ok(Self { _file: file })
    }
}

fn runtime_directory() -> Result<PathBuf, AcquireError> {
    if let Some(path) = std::env::var_os("XDG_RUNTIME_DIR") {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            return Ok(path.join("my-cosmic-panel"));
        }
        return Err(AcquireError::Io(
            "XDG_RUNTIME_DIR must be an absolute path".into(),
        ));
    }

    let cache_home = if let Some(path) = std::env::var_os("XDG_CACHE_HOME") {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            return Err(AcquireError::Io(
                "XDG_CACHE_HOME must be an absolute path".into(),
            ));
        }
        path
    } else {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| AcquireError::Io("HOME is not set".into()))?;
        if !home.is_absolute() {
            return Err(AcquireError::Io("HOME must be an absolute path".into()));
        }
        home.join(".cache")
    };
    Ok(cache_home.join("my-cosmic-panel"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn lock_prevents_a_second_instance_and_releases_on_drop() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock must be after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "my-cosmic-panel-lock-{}-{nonce}",
            std::process::id()
        ));

        let first = InstanceLock::acquire_at(&path).expect("first lock should succeed");
        assert_eq!(
            InstanceLock::acquire_at(&path).err(),
            Some(AcquireError::AlreadyRunning)
        );
        drop(first);
        let second = InstanceLock::acquire_at(&path).expect("lock should be released on drop");
        drop(second);
        let _ = std::fs::remove_file(path);
    }
}
