//! Zajištění, že běží jen jedna instance aplikace nad stejnou datovou složkou.
//!
//! Dvě instance by si navzájem přepisovaly `notes.json`. Používáme zámek
//! souboru `lepik.lock` (na Windows `LockFileEx`, na Linuxu `flock`); systém
//! zámek uvolní i při pádu aplikace, takže nikdy nezůstane "viset".

use std::{
    fs::{File, OpenOptions, TryLockError},
    io,
    path::Path,
};

/// Držený zámek – platí, dokud hodnota existuje.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

#[derive(Debug)]
pub enum Acquire {
    /// Jsme jediná instance.
    Acquired(InstanceLock),
    /// Jiná instance už běží.
    AlreadyRunning,
    /// Zámek nejde vytvořit (např. složka jen pro čtení) – pokračujeme bez něj.
    Unavailable(io::Error),
}

pub fn acquire(data_dir: &Path) -> Acquire {
    let file = match OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data_dir.join("lepik.lock"))
    {
        Ok(file) => file,
        Err(e) => return Acquire::Unavailable(e),
    };
    match file.try_lock() {
        Ok(()) => Acquire::Acquired(InstanceLock { _file: file }),
        Err(TryLockError::WouldBlock) => Acquire::AlreadyRunning,
        Err(TryLockError::Error(e)) => Acquire::Unavailable(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_instance_is_detected_and_lock_is_released() {
        let dir = tempfile::tempdir().unwrap();
        let first = acquire(dir.path());
        assert!(matches!(first, Acquire::Acquired(_)));
        assert!(matches!(acquire(dir.path()), Acquire::AlreadyRunning));
        drop(first);
        assert!(matches!(acquire(dir.path()), Acquire::Acquired(_)));
    }

    #[test]
    fn different_data_dirs_do_not_conflict() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let _la = acquire(a.path());
        assert!(matches!(acquire(b.path()), Acquire::Acquired(_)));
    }
}
