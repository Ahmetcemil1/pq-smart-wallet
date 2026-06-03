mod key_gen;
mod signing;

use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct WasmKeypair {
    pub mnemonic: String,
    pub public_key: String, // hex encoded
    pub secret_key: String, // hex encoded
    pub address: String,    // 0x + 20-byte hex hash of public key
}

/// Generates a new random BIP-39 mnemonic phrase (12 words, English) for WASM.
#[wasm_bindgen]
pub fn wasm_generate_mnemonic() -> Result<String, JsValue> {
    key_gen::generate_mnemonic().map_err(|e| JsValue::from_str(&e))
}

/// Derives public key, secret key, and wallet address from mnemonic.
/// Returns a serialized JS object matching WasmKeypair.
#[wasm_bindgen]
pub fn wasm_derive_keypair(mnemonic: &str, password: &str) -> Result<JsValue, JsValue> {
    let seed = key_gen::derive_seed(mnemonic, password)
        .map_err(|e| JsValue::from_str(&e))?;
    let (pk, sk) = key_gen::generate_keypair_from_seed(&seed)
        .map_err(|e| JsValue::from_str(&e))?;
    
    // Compute a mock smart-contract wallet address from the public key hash.
    // In production Account Abstraction, CREATE2 is used, but for identifying
    // the wallet, a hash of the ML-DSA public key is a secure standard.
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(&pk);
    let hash = hasher.finalize();
    let address = format!("0x{}", hex::encode(&hash[12..32])); // last 20 bytes

    let kp = WasmKeypair {
        mnemonic: mnemonic.to_string(),
        public_key: hex::encode(pk),
        secret_key: hex::encode(sk),
        address,
    };

    serde_wasm_bindgen::to_value(&kp).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Signs a message using a hex-encoded secret key.
/// Returns hex-encoded signature.
#[wasm_bindgen]
pub fn wasm_sign_message(secret_key_hex: &str, message_bytes: &[u8]) -> Result<String, JsValue> {
    let sk = hex::decode(secret_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid hex for secret key: {}", e)))?;
    let sig = signing::sign_message(&sk, message_bytes)
        .map_err(|e| JsValue::from_str(&e))?;
    Ok(hex::encode(sig))
}

/// Verifies a signature for a given message with a hex-encoded public key.
#[wasm_bindgen]
pub fn wasm_verify_signature(public_key_hex: &str, message_bytes: &[u8], signature_hex: &str) -> Result<bool, JsValue> {
    let pk = hex::decode(public_key_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid hex for public key: {}", e)))?;
    let sig = hex::decode(signature_hex)
        .map_err(|e| JsValue::from_str(&format!("Invalid hex for signature: {}", e)))?;
    signing::verify_signature(&pk, message_bytes, &sig)
        .map_err(|e| JsValue::from_str(&e))
}
