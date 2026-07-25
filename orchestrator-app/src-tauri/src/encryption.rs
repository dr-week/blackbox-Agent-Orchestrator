use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::rngs::OsRng;
use rand::RngCore;
use zeroize::Zeroizing;

/// Simple AES-256-GCM encryption for API key storage at rest.
/// Uses a derived key from a machine-specific seed + application context.

const KEY_SIZE: usize = 32; // AES-256
const NONCE_SIZE: usize = 12; // GCM standard

/// Generate a random encryption key.
pub fn generate_encryption_key() -> String {
    let mut key = [0u8; KEY_SIZE];
    OsRng.fill_bytes(&mut key);
    BASE64.encode(key)
}

/// Get the encryption key: uses the provided base64 key or generates one.
/// In production, this would come from OS keychain. Here we derive from
/// a stored key file or use the provided key.
fn get_key(encoded_key: &str) -> Result<Vec<u8>, String> {
    BASE64
        .decode(encoded_key)
        .map_err(|e| format!("Invalid key encoding: {}", e))
}

/// Encrypt a plaintext string using AES-256-GCM.
/// Returns base64(nonce + ciphertext).
pub fn encrypt(plaintext: &str, encoded_key: &str) -> Result<String, String> {
    let key = get_key(encoded_key)?;
    let key_arr: [u8; KEY_SIZE] = key
        .try_into()
        .map_err(|_| "Key must be 32 bytes".to_string())?;

    use aes_gcm::{Aes256Gcm, Key, KeyInit, Nonce};
    use aes_gcm::aead::Aead;

    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_arr));

    let mut nonce_bytes = [0u8; NONCE_SIZE];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Combine nonce + ciphertext
    let mut combined = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(BASE64.encode(combined))
}

/// Decrypt a previously encrypted string.
/// Expects base64(nonce + ciphertext).
pub fn decrypt(encrypted: &str, encoded_key: &str) -> Result<Zeroizing<String>, String> {
    let key = get_key(encoded_key)?;
    let key_arr: [u8; KEY_SIZE] = key
        .try_into()
        .map_err(|_| "Key must be 32 bytes".to_string())?;

    use aes_gcm::{Aes256Gcm, Key, KeyInit, Nonce};
    use aes_gcm::aead::Aead;

    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key_arr));

    let combined = BASE64
        .decode(encrypted)
        .map_err(|e| format!("Invalid base64: {}", e))?;

    if combined.len() < NONCE_SIZE {
        return Err("Ciphertext too short".to_string());
    }

    let (nonce_bytes, ciphertext) = combined.split_at(NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    Ok(Zeroizing::new(
        String::from_utf8(plaintext).map_err(|_| "Invalid UTF-8".to_string())?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = generate_encryption_key();
        let original = "sk-abc123secretkeyvalue";

        let encrypted = encrypt(original, &key).expect("Encryption should succeed");
        let decrypted = decrypt(&encrypted, &key).expect("Decryption should succeed");

        assert_eq!(*decrypted, original);
    }

    #[test]
    fn test_different_keys_fail() {
        let key1 = generate_encryption_key();
        let key2 = generate_encryption_key();
        let original = "test-value";

        let encrypted = encrypt(original, &key1).expect("Encryption should succeed");
        let result = decrypt(&encrypted, &key2);

        assert!(result.is_err(), "Decryption with wrong key should fail");
    }

    #[test]
    fn test_encrypted_values_differ() {
        let key = generate_encryption_key();
        let value = "same-value";

        let enc1 = encrypt(value, &key).expect("First encryption");
        let enc2 = encrypt(value, &key).expect("Second encryption");

        // Same plaintext should produce different ciphertexts (nonce randomizes)
        assert_ne!(enc1, enc2, "Encrypted values should differ due to nonce");
    }
}

