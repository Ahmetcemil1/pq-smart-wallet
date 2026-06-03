# 🛡️ PQ-SmartWallet (Post-Quantum ERC-4337 Account Abstraction)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Ethereum Public Good](https://img.shields.io/badge/Public_Good-Ethereum_Ecosystem-blue.svg)]()

> A Next-Generation Account Abstraction (ERC-4337) Wallet Protocol secured by NIST-Standard Post-Quantum Cryptography (ML-DSA-65 / FIPS 204).

## 🌍 The Mission (Public Good)

As quantum computing advances, the traditional Elliptic Curve Cryptography (ECDSA/secp256k1) securing Ethereum faces a critical existential threat from Shor's Algorithm. While current hardware wallets lack the RAM/CPU capacity to process large lattice-based cryptographic signatures, the Ethereum ecosystem urgently requires an immediate, software-defined migration path.

**PQ-SmartWallet** is an open-source public good designed to provide Ethereum builders and users with a drop-in cryptographic infrastructure for the quantum era. It uniquely combines **Module Learning with Errors (M-LWE)** lattice mathematics with the **ERC-4337 Smart Account** standard.

## 🏗️ Architecture & Developer Tools

This project is designed as a modular developer stack, allowing builders to easily integrate quantum resistance into their dApps:

1. **`core/` (Rust & WebAssembly Engine):** 
   A pure-Rust implementation utilizing the `crystals-dilithium` crate. It deterministically generates ML-DSA-65 keypairs from BIP-39 mnemonics and securely signs transaction payloads entirely within the browser's sandbox.
2. **`contracts/` (Solidity Smart Accounts):** 
   ERC-4337 compatible smart contracts (`QuantumWallet.sol`, `QuantumWalletFactory.sol`). Capable of verifying 3,309-byte post-quantum signatures on-chain while supporting standard Account Abstraction features (Paymasters, Social Recovery, Gas Abstraction).
3. **`web/` (Next.js Integration):** 
   A production-ready reference dashboard demonstrating dynamic WASM loading, real-time signature generation, and theoretical quantum threat simulations.

## 🚀 Getting Started

### Prerequisites
- Node.js 18+
- Rust (Cargo)
- `wasm-pack`

### 1. Build the WASM Core
```bash
cd core
wasm-pack build --target web --out-dir ../web/node_modules/pq-wallet-core
```

### 2. Run the Dashboard
```bash
cd web
npm install
npm run dev
```

### 3. Deploy Smart Contracts (Testnet)
```bash
cd contracts
npm install
npx hardhat compile
npx hardhat run scripts/deploy.ts --network sepolia
```

## 🔒 Security Notice
This is a research-grade prototype intended to accelerate the EVM's transition to quantum-safe standards. The smart contracts require formal auditing before Mainnet deployment.

## 📄 License
This project is licensed under the MIT License - see the LICENSE file for details. Built for the Ethereum community.
