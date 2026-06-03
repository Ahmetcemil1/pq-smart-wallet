# 🛡️ PQ-SmartWallet — Post-Quantum ERC-4337 on Arbitrum

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Arbitrum](https://img.shields.io/badge/Network-Arbitrum-12AAFF.svg)](https://arbitrum.io)
[![FIPS 204](https://img.shields.io/badge/NIST-ML--DSA--65_(FIPS_204)-green.svg)]()
[![Open Source Public Good](https://img.shields.io/badge/Public_Good-Ethereum_%2B_Arbitrum-blue.svg)]()

> The first post-quantum Account Abstraction wallet built natively for the **Arbitrum** ecosystem. Secured by NIST-standard lattice-based cryptography (ML-DSA-65 / FIPS 204), compiled to WebAssembly from pure Rust.

---

## 🌍 The Problem

Quantum computers running **Shor's Algorithm** will break the Elliptic Curve Cryptography (ECDSA/secp256k1) that secures every wallet on Ethereum and Arbitrum. Current hardware wallets (Ledger, Trezor) lack the RAM and CPU to process the massive lattice-based signatures required for post-quantum security (1,952-byte public keys, 3,309-byte signatures vs. the current 32-byte keys).

## 💡 Our Solution

**PQ-SmartWallet** provides an immediate, software-defined quantum migration path — no new hardware required. Users can create a post-quantum secure smart wallet directly in their browser, powered by Arbitrum's low gas fees and Account Abstraction (ERC-4337).

### Why Arbitrum?

| Feature | Ethereum L1 | Arbitrum L2 |
|---|---|---|
| ML-DSA-65 signature verification gas cost | ~2M gas ($40+) | ~2M gas (**$0.02**) |
| Account Abstraction support | Via bundlers | **Native + ERC-4337** |
| Stylus (Rust smart contracts) | ❌ Not available | ✅ **Native support** |
| Transaction finality | ~12 minutes | **~250ms** |

Arbitrum's **Stylus** technology allows us to move the compute-heavy lattice mathematics from Solidity into native Rust — reducing verification costs by up to **90%**.

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Browser (Client)                      │
│  ┌──────────────────────────────────────────────────┐   │
│  │  Pure Rust → WebAssembly (WASM) Engine            │   │
│  │  • BIP-39 Mnemonic derivation                     │   │
│  │  • ML-DSA-65 Key Generation (FIPS 204)            │   │
│  │  • Transaction Signing (3,309-byte signatures)    │   │
│  └──────────────────────────────────────────────────┘   │
│                         │                                │
│                    Signed UserOp                         │
│                         ▼                                │
│  ┌──────────────────────────────────────────────────┐   │
│  │          Arbitrum Sepolia / One (L2)               │   │
│  │  • QuantumWalletFactory.sol (CREATE2)             │   │
│  │  • QuantumWallet.sol (ERC-4337 IAccount)          │   │
│  │  • EntryPoint v0.6 (Infinitism)                   │   │
│  └──────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
```

### Project Structure

| Directory | Technology | Purpose |
|---|---|---|
| `core/` | Rust + WebAssembly | ML-DSA-65 key generation, signing, and verification engine |
| `contracts/` | Solidity + Hardhat | ERC-4337 smart wallet contracts, configured for Arbitrum Sepolia |
| `web/` | Next.js + TypeScript | Production-ready dashboard with real-time WASM signing |

---

## 🚀 Getting Started

### Prerequisites
- Node.js 18+
- Rust toolchain + `wasm-pack`

### 1. Build the WASM Cryptographic Core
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

### 3. Deploy to Arbitrum Sepolia
```bash
cd contracts
cp .env.example .env
# Edit .env with your deployer private key
# Get testnet ETH: https://faucet.quicknode.com/arbitrum/sepolia
npm install
npx hardhat run scripts/deploy.js --network arbitrumSepolia
```

---

## 🗺️ Roadmap

### Phase 1 — Core Infrastructure ✅ (Complete)
- [x] Pure-Rust ML-DSA-65 engine compiled to WASM
- [x] BIP-39 mnemonic → deterministic PQ keypair derivation
- [x] ERC-4337 QuantumWallet + Factory smart contracts
- [x] Interactive web dashboard with real signing
- [x] Arbitrum Sepolia network configuration

### Phase 2 — Arbitrum Stylus Integration (Grant-funded)
- [ ] Port ML-DSA-65 signature verification from Solidity to Arbitrum Stylus (Rust)
- [ ] Achieve 90% gas reduction for on-chain PQ signature verification
- [ ] Integrate with Arbitrum-native ERC-4337 bundlers (Pimlico, Biconomy)

### Phase 3 — Production & Ecosystem
- [ ] Formal security audit of smart contracts
- [ ] Mainnet deployment on Arbitrum One
- [ ] SDK/library for other Arbitrum dApps to integrate PQ signing
- [ ] EIP proposal for standardized PQ signature format on EVM

---

## 🔒 Security Notice
This is a research-grade prototype intended to accelerate the EVM's transition to quantum-safe standards. The smart contracts require formal auditing before Mainnet deployment.

## 📄 License
MIT License — Built as an open-source public good for the Ethereum & Arbitrum ecosystems.
