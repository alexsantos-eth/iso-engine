use std::fmt;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(target_arch = "wasm32")]
#[expect(unsafe_code, reason = "the page answers these, in web/iso-engine.js")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_engine_take(at: *mut u8);
    fn iso_engine_storage_read(key: *const u8, key_length: usize) -> usize;
    fn iso_engine_storage_write(
        key: *const u8,
        key_length: usize,
        text: *const u8,
        length: usize,
    ) -> i32;
    fn iso_engine_storage_remove(key: *const u8, key_length: usize) -> i32;
}

/// Takes the text the page holds, given one more than its size; 0 when there is none.
#[cfg(target_arch = "wasm32")]
#[expect(unsafe_code, reason = "the page writes as many bytes as it said")]
pub(super) fn take(size: usize) -> Option<String> {
    let mut bytes = vec![0; size.checked_sub(1)?];
    unsafe { iso_engine_take(bytes.as_mut_ptr()) };
    String::from_utf8(bytes).ok()
}

/// Where a game keeps its saves and settings: a folder, or the storage of the browser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    folder: PathBuf,
}

/// Why something could not be kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError {
    /// What could not be written or removed.
    pub name: String,
    /// What the device says about it.
    pub detail: String,
}

impl fmt::Display for StorageError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "could not keep {}: {}", self.name, self.detail)
    }
}

impl std::error::Error for StorageError {}

impl Storage {
    /// A storage in `folder`, made the first time something is kept. In a browser its name goes before each key.
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// The folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// An error about `name`.
    fn error(name: &str, detail: impl fmt::Display) -> StorageError {
        StorageError {
            name: name.to_owned(),
            detail: detail.to_string(),
        }
    }

    /// The text kept as `name`, or `None` when there is none.
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unsafe_code, reason = "the page only reads what it is given")
    )]
    pub fn read(&self, name: &str) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            let key = self.key(name);
            take(unsafe { iso_engine_storage_read(key.as_ptr(), key.len()) })
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            fs::read_to_string(self.folder.join(name)).ok()
        }
    }

    /// Keeps `text` as `name`, in place of what was there. If it fails midway, what was there stays.
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unsafe_code, reason = "the page only reads what it is given")
    )]
    pub fn write(&self, name: &str, text: &str) -> Result<(), StorageError> {
        #[cfg(target_arch = "wasm32")]
        {
            let key = self.key(name);
            let (at, length) = (key.as_ptr(), key.len());
            let kept = unsafe { iso_engine_storage_write(at, length, text.as_ptr(), text.len()) };
            (kept != 0)
                .then_some(())
                .ok_or_else(|| Self::error(name, "the browser did not let it"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let half_done = self.folder.join(format!("{name}.tmp"));
            fs::create_dir_all(&self.folder)
                .and_then(|()| fs::write(&half_done, text))
                .and_then(|()| fs::rename(&half_done, self.folder.join(name)))
                .map_err(|error| Self::error(name, error))
        }
    }

    /// Forgets what is kept as `name`. It is fine if there was nothing.
    #[cfg_attr(
        target_arch = "wasm32",
        expect(unsafe_code, reason = "the page only reads what it is given")
    )]
    pub fn remove(&self, name: &str) -> Result<(), StorageError> {
        #[cfg(target_arch = "wasm32")]
        {
            let key = self.key(name);
            let gone = unsafe { iso_engine_storage_remove(key.as_ptr(), key.len()) };
            (gone != 0)
                .then_some(())
                .ok_or_else(|| Self::error(name, "the browser did not let it"))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match fs::remove_file(self.folder.join(name)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    Err(Self::error(name, error))
                }
                _ => Ok(()),
            }
        }
    }

    /// What is kept as `name`, read from JSON; `None` when there is none or it makes no sense.
    pub fn read_json<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_str(&self.read(name)?).ok()
    }

    /// Keeps `value` as `name`, in JSON.
    pub fn write_json(&self, name: &str, value: &impl Serialize) -> Result<(), StorageError> {
        let text = serde_json::to_string(value).map_err(|error| Self::error(name, error))?;
        self.write(name, &text)
    }

    /// The key of `name` in the storage of the browser.
    #[cfg(target_arch = "wasm32")]
    fn key(&self, name: &str) -> String {
        format!("{}/{name}", self.folder.display())
    }
}

#[cfg(test)]
#[path = "storage.test.rs"]
mod tests;
