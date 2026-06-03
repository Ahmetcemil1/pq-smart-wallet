use crystals_dilithium::ml_dsa_65::{PublicKey, SecretKey};
use crystals_dilithium::RandomMode;

/// Signs a message using a serialized ML-DSA-65 secret key.
/// Returns the signature bytes (exactly 3309 bytes for ML-DSA-65).
pub fn sign_message(secret_key_bytes: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    let secret_key = SecretKey::from_bytes(secret_key_bytes)
        .map_err(|e| format!("Failed to parse secret key: {}", e))?;
    
    let signature = secret_key.sign(message, None, RandomMode::Deterministic)
        .ok_or_else(|| "Failed to generate signature (invalid context or parameters)".to_string())?;
    
    Ok(signature.to_vec())
}

/// Verifies a message signature using a serialized ML-DSA-65 public key.
pub fn verify_signature(public_key_bytes: &[u8], message: &[u8], signature_bytes: &[u8]) -> Result<bool, String> {
    let public_key = PublicKey::from_bytes(public_key_bytes)
        .map_err(|e| format!("Failed to parse public key: {}", e))?;
    
    let is_valid = public_key.verify(message, signature_bytes, None);
    Ok(is_valid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_gen::{generate_mnemonic, derive_seed, generate_keypair_from_seed};

    #[test]
    fn test_sign_verify_flow() {
        let mnemonic = generate_mnemonic().unwrap();
        println!("\n=== YENİ MNEMONIC ÜRETİLDİ ===");
        println!("{}", mnemonic);

        let seed = derive_seed(&mnemonic, "grup-parolasi").unwrap();
        println!("\n=== DETERMINISTIK TOHUM (SEED) ===");
        println!("{}", hex::encode(seed));

        let (pk, sk) = generate_keypair_from_seed(&seed).unwrap();
        println!("\n=== ML-DSA-65 AÇIK ANAHTAR (PUBLIC KEY - İlk 32 Byte) ===");
        println!("{}", hex::encode(&pk[..32]));
        println!("Toplam Boyut: {} Byte", pk.len());

        println!("\n=== ML-DSA-65 GİZLİ ANAHTAR (SECRET KEY - İlk 32 Byte) ===");
        println!("{}", hex::encode(&sk[..32]));
        println!("Toplam Boyut: {} Byte", sk.len());

        let message = b"Transaction payload: transfer 0.5 ETH";
        let signature = sign_message(&sk, message).unwrap();
        println!("\n=== GERÇEK ML-DSA-65 KUANTUM SONRASI İMZA (İlk 32 Byte) ===");
        println!("{}", hex::encode(&signature[..32]));
        println!("Toplam İmza Boyutu: {} Byte", signature.len());

        let is_valid = verify_signature(&pk, message, &signature).unwrap();
        println!("\n=== EVM DOĞRULAMA DURUMU ===");
        println!("İmza Geçerli mi? -> {}", is_valid);
        assert!(is_valid);

        let is_invalid = verify_signature(&pk, b"modified transaction payload", &signature).unwrap();
        assert!(!is_invalid);
    }
}
