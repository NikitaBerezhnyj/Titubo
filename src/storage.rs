use serde::Serialize;
use serde::de::DeserializeOwned;
use std::{fs, io, path::Path};

pub fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, serde_json::to_vec(value)?)?;
    fs::rename(temporary, path)
}

pub fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// Moves an unreadable file aside so the next save cannot destroy it.
pub fn set_aside(path: &Path, error: io::Error) -> String {
    let backup = path.with_extension("bak");
    match fs::rename(path, &backup) {
        Ok(()) => format!(
            "{} could not be read, copy kept in {}",
            path.display(),
            backup.display()
        ),
        Err(_) => format!("{} could not be read: {error}", path.display()),
    }
}
