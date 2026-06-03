use bip39::{Mnemonic, MnemonicType, Language, Seed};
use sha2::{Sha256, Digest};
use crystals_dilithium::ml_dsa_65::Keypair;

/// Generates a new random BIP-39 mnemonic phrase (12 words, English).
pub fn generate_mnemonic() -> Result<String, String> {
    let mnemonic = Mnemonic::new(MnemonicType::Words12, Language::English);
    Ok(mnemonic.phrase().to_string())
}

/// Derives a 32-byte seed from a BIP-39 mnemonic and optional password using SHA-256.
pub fn derive_seed(mnemonic_str: &str, password: &str) -> Result<[u8; 32], String> {
    let mnemonic = Mnemonic::from_phrase(mnemonic_str, Language::English)
        .map_err(|e| format!("Invalid mnemonic phrase: {}", e))?;
    
    // In tiny-bip39, Seed::new returns a Seed object, from which we can extract bytes
    let seed_struct = Seed::new(&mnemonic, password);
    let bip39_seed = seed_struct.as_bytes();
    
    // Hash the 64-byte seed with SHA-256 to obtain a secure 32-byte seed for ML-DSA
    let mut hasher = Sha256::new();
    hasher.update(bip39_seed);
    let result = hasher.finalize();
    
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&result);
    Ok(seed)
}

/// Generates an ML-DSA-65 Keypair deterministically from a 32-byte seed.
/// Returns (public_key_bytes, secret_key_bytes).
pub fn generate_keypair_from_seed(seed: &[u8; 32]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let keypair = Keypair::generate(Some(seed))
        .map_err(|e| format!("Failed to generate ML-DSA keypair: {}", e))?;
    
    // Keypair fields are public structs (PublicKey/SecretKey) that support .to_bytes()
    Ok((keypair.public.to_bytes().to_vec(), keypair.secret.to_bytes().to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mnemonic_and_keypair_derivation() {
        let mnemonic = generate_mnemonic().unwrap();
        assert_eq!(mnemonic.split_whitespace().count(), 12);

        let seed1 = derive_seed(&mnemonic, "test-password").unwrap();
        let seed2 = derive_seed(&mnemonic, "test-password").unwrap();
        assert_eq!(seed1, seed2); // Must be deterministic

        let (pk1, sk1) = generate_keypair_from_seed(&seed1).unwrap();
        let (pk2, sk2) = generate_keypair_from_seed(&seed2).unwrap();
        assert_eq!(pk1, pk2); // Must be deterministic
        assert_eq!(sk1, sk2);
    }
}
