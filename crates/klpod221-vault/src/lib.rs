// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Encrypted secret vault primitives shared across the klpod221 app ecosystem.
//!
//! Pure Rust with zero UI dependencies — safe to use in GPUI apps (`kerminal`,
//! `kreq`, DB Client) and Tauri backends (Mail Client).
//!
//! Features:
//! - AES-256-GCM authenticated encryption with random 96-bit nonces
//! - Argon2id master-password key derivation
//! - `Zeroize` + `ZeroizeOnDrop` for secret keys and decrypted plaintexts
//! - JSON-serializable [`EncryptedPayload`], [`PasswordEnvelope`], and [`VaultFile`]
//! - Optional OS keychain helpers behind the `keychain` feature flag

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::Argon2;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

pub const ENVELOPE_VERSION: u8 = 1;
pub const KEY_LEN: usize = 32;
pub const NONCE_LEN: usize = 12;
pub const SALT_LEN: usize = 16;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("invalid password or corrupted ciphertext")]
    InvalidPassword,
    #[error("cryptographic error: {0}")]
    Crypto(String),
    #[error("serialization error: {0}")]
    Serialization(String),
    #[error("encoding error: {0}")]
    Encoding(String),
    #[cfg(feature = "keychain")]
    #[error("keychain error: {0}")]
    Keychain(String),
}

/// 256-bit symmetric master key automatically wiped from memory on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct MasterKey([u8; KEY_LEN]);

impl MasterKey {
    /// Generates a cryptographically random 256-bit master key using `OsRng`.
    pub fn generate() -> Self {
        let mut key = [0u8; KEY_LEN];
        OsRng.fill_bytes(&mut key);
        Self(key)
    }

    /// Constructs a master key from raw bytes.
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }

    /// Derives a 256-bit master key from a password and 16-byte salt using Argon2id.
    pub fn derive_from_password(password: &str, salt: &[u8; SALT_LEN]) -> Result<Self, VaultError> {
        let mut key = [0u8; KEY_LEN];
        Argon2::default()
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .map_err(|e| VaultError::Crypto(format!("argon2id derivation failed: {e}")))?;
        Ok(Self(key))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

/// Generates a random 16-byte salt suitable for [`MasterKey::derive_from_password`].
pub fn generate_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// Base64-encoded AES-256-GCM ciphertext with its random 96-bit nonce.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedPayload {
    pub version: u8,
    pub nonce: String,
    pub ciphertext: String,
}

/// Self-contained password-encrypted payload including the Argon2id salt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordEnvelope {
    pub version: u8,
    pub salt: String,
    pub payload: EncryptedPayload,
}

/// Encrypts raw bytes with AES-256-GCM using a [`MasterKey`].
pub fn encrypt(key: &MasterKey, plaintext: &[u8]) -> Result<EncryptedPayload, VaultError> {
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes())
        .map_err(|e| VaultError::Crypto(format!("cipher init failed: {e}")))?;
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| VaultError::Crypto(format!("encryption failed: {e}")))?;

    Ok(EncryptedPayload {
        version: ENVELOPE_VERSION,
        nonce: B64.encode(nonce_bytes),
        ciphertext: B64.encode(ciphertext),
    })
}

/// Decrypts an [`EncryptedPayload`] with AES-256-GCM using a [`MasterKey`].
pub fn decrypt(key: &MasterKey, payload: &EncryptedPayload) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    if payload.version != ENVELOPE_VERSION {
        return Err(VaultError::Crypto(format!(
            "unsupported envelope version: {}",
            payload.version
        )));
    }
    let nonce_bytes = B64
        .decode(&payload.nonce)
        .map_err(|e| VaultError::Encoding(format!("invalid nonce base64: {e}")))?;
    if nonce_bytes.len() != NONCE_LEN {
        return Err(VaultError::Encoding(format!(
            "expected {NONCE_LEN}-byte nonce, got {}",
            nonce_bytes.len()
        )));
    }
    let ct = B64
        .decode(&payload.ciphertext)
        .map_err(|e| VaultError::Encoding(format!("invalid ciphertext base64: {e}")))?;

    let cipher = Aes256Gcm::new_from_slice(key.as_bytes())
        .map_err(|e| VaultError::Crypto(format!("cipher init failed: {e}")))?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_ref())
        .map_err(|_| VaultError::InvalidPassword)?;
    Ok(Zeroizing::new(plaintext))
}

/// Encrypts a UTF-8 string using a [`MasterKey`].
pub fn encrypt_str(key: &MasterKey, plaintext: &str) -> Result<EncryptedPayload, VaultError> {
    encrypt(key, plaintext.as_bytes())
}

/// Decrypts an [`EncryptedPayload`] back into a zeroizing UTF-8 string.
pub fn decrypt_str(key: &MasterKey, payload: &EncryptedPayload) -> Result<Zeroizing<String>, VaultError> {
    let bytes = decrypt(key, payload)?;
    let s = String::from_utf8(bytes.to_vec())
        .map_err(|e| VaultError::Encoding(format!("decrypted data is not valid UTF-8: {e}")))?;
    Ok(Zeroizing::new(s))
}

/// Encrypts raw bytes directly under a user password via Argon2id + AES-256-GCM.
pub fn encrypt_with_password(password: &str, plaintext: &[u8]) -> Result<PasswordEnvelope, VaultError> {
    let salt = generate_salt();
    let key = MasterKey::derive_from_password(password, &salt)?;
    let payload = encrypt(&key, plaintext)?;
    Ok(PasswordEnvelope {
        version: ENVELOPE_VERSION,
        salt: B64.encode(salt),
        payload,
    })
}

/// Decrypts a [`PasswordEnvelope`] using the user password.
pub fn decrypt_with_password(
    password: &str,
    envelope: &PasswordEnvelope,
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    if envelope.version != ENVELOPE_VERSION {
        return Err(VaultError::Crypto(format!(
            "unsupported envelope version: {}",
            envelope.version
        )));
    }
    let salt_vec = B64
        .decode(&envelope.salt)
        .map_err(|e| VaultError::Encoding(format!("invalid salt base64: {e}")))?;
    let salt: [u8; SALT_LEN] = salt_vec
        .try_into()
        .map_err(|_| VaultError::Encoding(format!("expected {SALT_LEN}-byte salt")))?;
    let key = MasterKey::derive_from_password(password, &salt)?;
    decrypt(&key, &envelope.payload)
}

/// Key-value secret store persisted as an encrypted JSON [`PasswordEnvelope`].
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultFile {
    pub secrets: BTreeMap<String, String>,
}

impl VaultFile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.secrets.insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.secrets.get(key).map(String::as_str)
    }

    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.secrets.remove(key)
    }

    /// Serializes and encrypts the vault into a JSON string protected by `password`.
    pub fn to_encrypted_json(&self, password: &str) -> Result<String, VaultError> {
        let raw = Zeroizing::new(
            serde_json::to_vec(self)
                .map_err(|e| VaultError::Serialization(e.to_string()))?,
        );
        let env = encrypt_with_password(password, &raw)?;
        serde_json::to_string_pretty(&env).map_err(|e| VaultError::Serialization(e.to_string()))
    }

    /// Decrypts and deserializes a vault from a JSON string created by [`Self::to_encrypted_json`].
    pub fn from_encrypted_json(json: &str, password: &str) -> Result<Self, VaultError> {
        let env: PasswordEnvelope =
            serde_json::from_str(json).map_err(|e| VaultError::Serialization(e.to_string()))?;
        let raw = decrypt_with_password(password, &env)?;
        serde_json::from_slice(&raw).map_err(|e| VaultError::Serialization(e.to_string()))
    }
}

#[cfg(feature = "keychain")]
pub mod keychain {
    //! Thin wrapper over the platform OS keychain (`keyring`).

    use crate::VaultError;
    use keyring::Entry;
    use zeroize::Zeroizing;

    pub fn store_secret(service: &str, account: &str, secret: &str) -> Result<(), VaultError> {
        let entry = Entry::new(service, account)
            .map_err(|e| VaultError::Keychain(e.to_string()))?;
        entry
            .set_password(secret)
            .map_err(|e| VaultError::Keychain(e.to_string()))
    }

    pub fn load_secret(service: &str, account: &str) -> Result<Option<Zeroizing<String>>, VaultError> {
        let entry = Entry::new(service, account)
            .map_err(|e| VaultError::Keychain(e.to_string()))?;
        match entry.get_password() {
            Ok(pw) => Ok(Some(Zeroizing::new(pw))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(VaultError::Keychain(e.to_string())),
        }
    }

    pub fn delete_secret(service: &str, account: &str) -> Result<(), VaultError> {
        let entry = Entry::new(service, account)
            .map_err(|e| VaultError::Keychain(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(VaultError::Keychain(e.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_key_encrypt_decrypt_round_trip() {
        let key = MasterKey::generate();
        let payload = encrypt_str(&key, "super-secret-token").unwrap();
        let dec = decrypt_str(&key, &payload).unwrap();
        assert_eq!(dec.as_str(), "super-secret-token");

        let other = MasterKey::generate();
        assert!(decrypt_str(&other, &payload).is_err());
    }

    #[test]
    fn password_envelope_round_trip_and_wrong_password() {
        let env = encrypt_with_password("correct-horse", b"api-key-123").unwrap();
        let dec = decrypt_with_password("correct-horse", &env).unwrap();
        assert_eq!(dec.as_slice(), b"api-key-123");

        assert!(matches!(
            decrypt_with_password("wrong-password", &env),
            Err(VaultError::InvalidPassword)
        ));
    }

    #[test]
    fn vault_file_json_round_trip() {
        let mut vault = VaultFile::new();
        vault.set("OPENAI_API_KEY", "sk-test-123");
        vault.set("DB_PASSWORD", "s3cr3t");

        let encrypted_json = vault.to_encrypted_json("master-pw").unwrap();
        assert!(!encrypted_json.contains("sk-test-123"));
        assert!(!encrypted_json.contains("s3cr3t"));

        let restored = VaultFile::from_encrypted_json(&encrypted_json, "master-pw").unwrap();
        assert_eq!(restored.get("OPENAI_API_KEY"), Some("sk-test-123"));
        assert_eq!(restored.get("DB_PASSWORD"), Some("s3cr3t"));
        assert!(VaultFile::from_encrypted_json(&encrypted_json, "nope").is_err());
    }
}
