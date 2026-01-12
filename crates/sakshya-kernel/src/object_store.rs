//! Content-addressed object store for file storage.

use crate::error::{KernelError, KernelResult};
use sakshya_types::crypto::{domain, Blake3Hash};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Content-addressed storage for objects (files).
pub struct ObjectStore {
    base_path: PathBuf,
}

impl ObjectStore {
    /// Create a new object store at the given base path.
    pub fn new(base_path: impl AsRef<Path>) -> KernelResult<Self> {
        let base_path = base_path.as_ref().to_path_buf();
        fs::create_dir_all(&base_path)?;
        Ok(Self { base_path })
    }

    /// Store content and return its hash.
    /// Returns (hash, storage_path, byte_size).
    pub fn store(&self, content: &[u8]) -> KernelResult<(Blake3Hash, PathBuf, u64)> {
        let hash = Blake3Hash::hash_with_domain(domain::OBJECT, content);
        let storage_path = self.hash_to_path(&hash);

        // Create parent directories
        if let Some(parent) = storage_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Write only if not already present (CAS dedup)
        if !storage_path.exists() {
            let mut file = File::create(&storage_path)?;
            file.write_all(content)?;
            file.sync_all()?;
        }

        Ok((hash, storage_path, content.len() as u64))
    }

    /// Store content from a file path.
    pub fn store_file(&self, source_path: impl AsRef<Path>) -> KernelResult<(Blake3Hash, PathBuf, u64)> {
        let content = fs::read(source_path)?;
        self.store(&content)
    }

    /// Store content from a reader, computing hash incrementally.
    pub fn store_stream<R: Read>(&self, mut reader: R) -> KernelResult<(Blake3Hash, PathBuf, u64)> {
        // Read all content first (for simplicity; could optimize with temp file)
        let mut content = Vec::new();
        reader.read_to_end(&mut content)?;
        self.store(&content)
    }

    /// Retrieve content by hash.
    pub fn retrieve(&self, hash: &Blake3Hash) -> KernelResult<Vec<u8>> {
        let path = self.hash_to_path(hash);
        if !path.exists() {
            return Err(KernelError::ObjectStore(format!(
                "object not found: {}",
                hash.short()
            )));
        }
        Ok(fs::read(&path)?)
    }

    /// Check if an object exists.
    pub fn exists(&self, hash: &Blake3Hash) -> bool {
        self.hash_to_path(hash).exists()
    }

    /// Verify an object's integrity.
    pub fn verify(&self, hash: &Blake3Hash) -> KernelResult<bool> {
        let content = self.retrieve(hash)?;
        let computed = Blake3Hash::hash_with_domain(domain::OBJECT, &content);
        Ok(computed == *hash)
    }

    /// Get the storage path for a hash.
    pub fn hash_to_path(&self, hash: &Blake3Hash) -> PathBuf {
        let hex = hash.to_hex();
        // Use first 2 chars as directory prefix for sharding
        self.base_path.join(&hex[..2]).join(&hex[2..])
    }

    /// Get the base path.
    pub fn base_path(&self) -> &Path {
        &self.base_path
    }

    /// Copy an object to a destination path.
    pub fn copy_to(&self, hash: &Blake3Hash, dest: impl AsRef<Path>) -> KernelResult<()> {
        let content = self.retrieve(hash)?;
        let mut file = File::create(dest)?;
        file.write_all(&content)?;
        file.sync_all()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_store_and_retrieve() {
        let temp = TempDir::new().unwrap();
        let store = ObjectStore::new(temp.path()).unwrap();

        let content = b"test content";
        let (hash, path, size) = store.store(content).unwrap();

        assert_eq!(size, content.len() as u64);
        assert!(path.exists());

        let retrieved = store.retrieve(&hash).unwrap();
        assert_eq!(retrieved, content);
    }

    #[test]
    fn test_deduplication() {
        let temp = TempDir::new().unwrap();
        let store = ObjectStore::new(temp.path()).unwrap();

        let content = b"duplicate content";
        let (hash1, path1, _) = store.store(content).unwrap();
        let (hash2, path2, _) = store.store(content).unwrap();

        assert_eq!(hash1, hash2);
        assert_eq!(path1, path2);
    }

    #[test]
    fn test_verify() {
        let temp = TempDir::new().unwrap();
        let store = ObjectStore::new(temp.path()).unwrap();

        let content = b"verify me";
        let (hash, _, _) = store.store(content).unwrap();

        assert!(store.verify(&hash).unwrap());
    }

    #[test]
    fn test_not_found() {
        let temp = TempDir::new().unwrap();
        let store = ObjectStore::new(temp.path()).unwrap();

        let fake_hash = Blake3Hash::hash(b"nonexistent");
        let result = store.retrieve(&fake_hash);
        assert!(result.is_err());
    }
}
