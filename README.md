<p align="center">
  <img src="https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white" alt="Solana"/>
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/TypeScript-007ACC?style=for-the-badge&logo=typescript&logoColor=white" alt="TypeScript"/>
  <img src="https://img.shields.io/badge/Node.js-339933?style=for-the-badge&logo=nodedotjs&logoColor=white" alt="Node.js"/>
</p>

<h1 align="center">Vanity Wallet Generator</h1>

<p align="center">
  <b>A high-performance tool for generating Solana keypairs with custom vanity addresses</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/License-MIT-green.svg" alt="License: MIT"/>
  <img src="https://img.shields.io/badge/PRs-welcome-brightgreen.svg" alt="PRs Welcome"/>
</p>

```
██╗   ██╗ █████╗ ███╗   ██╗██╗████████╗██╗   ██╗
██║   ██║██╔══██╗████╗  ██║██║╚══██╔══╝╚██╗ ██╔╝
██║   ██║███████║██╔██╗ ██║██║   ██║    ╚████╔╝
╚██╗ ██╔╝██╔══██║██║╚██╗██║██║   ██║     ╚██╔╝
 ╚████╔╝ ██║  ██║██║ ╚████║██║   ██║      ██║
  ╚═══╝  ╚═╝  ╚═╝╚═╝  ╚═══╝╚═╝   ╚═╝      ╚═╝
        Solana Vanity Address Generator
```

---

## Overview

Generate Solana wallet addresses that start with a specific prefix, end with a suffix, or both. Includes a Rust implementation (recommended) and a Node.js alternative.

| Feature | Description |
|---------|-------------|
| **Prefix & Suffix Matching** | Match the start, end, or both of an address |
| **Multi-threaded** | Parallel generation across all CPU cores |
| **Dual Implementation** | Rust for speed, Node.js for flexibility |
| **Case-insensitive Mode** | Optional case-insensitive matching for faster results |
| **Wallet Compatible** | Works with Solana CLI and Phantom |

---

## Quick Start

**Rust (Recommended)**

```bash
git clone https://github.com/dequaviousthe7th/vanity-wallet-generator.git
cd vanity-wallet-generator
cargo build --release --manifest-path rust/Cargo.toml
cargo run --release --manifest-path rust/Cargo.toml -- --prefix DEQ
```

**Node.js**

```bash
npm install && npm run build
node dist/cli.js --prefix DEQ
```

---

## Usage

```bash
# Prefix
--prefix DEQ

# Suffix
--suffix pump

# Both
--prefix mo --suffix sol --out ./keys/mo_sol.json

# Case-insensitive (faster)
--prefix MoMo --case-insensitive

# Scripting
--prefix sol --print-address-only --silent
```

---

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `-p, --prefix <prefix>` | Base58 prefix to match | - |
| `-s, --suffix <suffix>` | Base58 suffix to match | - |
| `-o, --out <path>` | Output keypair JSON path | `keys/<name>.json` |
| `--out-base58 <path>` | Output Base58 private key path | `keys/<name>.base58` |
| `-t, --threads <n>` | Number of worker threads | CPU core count |
| `--case-insensitive` | Case-insensitive matching | false |
| `--max-attempts <n>` | Stop after n attempts | unlimited |
| `--max-seconds <n>` | Stop after n seconds | unlimited |
| `--silent` | Suppress progress output | false |
| `--print-address-only` | Print only the address | false |
| `--checkpoint <path>` | Write progress checkpoint | - |

---

## Performance

Each additional character increases search time by ~58x. Rust is 10-50x faster than Node.js.

| Pattern Length | Approx. Time (8-core) | Difficulty |
|----------------|-----------------------|------------|
| 1-2 chars | < 1 second | Trivial |
| 3 chars | ~4 seconds | Moderate |
| 4 chars | ~4 minutes | Challenging |
| 5 chars | ~3-4 hours | Difficult |
| 6 chars | ~8-10 days | Very Difficult |

---

## Output

- **`keys/<name>.json`** — Solana CLI compatible keypair (64-byte array)
- **`keys/<name>.base58`** — Base58 private key for wallet imports (e.g. Phantom)

```bash
solana-keygen pubkey ./keys/momo.json
```

---

## Security

- Secret keys are never printed to stdout/stderr
- Output files have restricted permissions (0600)
- `keys/` directory is gitignored
- Uses cryptographically secure random generation

**Treat generated key files as sensitive. Anyone with access controls the wallet.**

---

## Disclaimer

This software is provided for **educational and personal use only**. Generated keys are your sole responsibility. Always verify addresses before funding and never share your private keys.

---

## License

MIT License — See [LICENSE](LICENSE) for details.

---

<p align="center">
  <b>Built by Dequavious</b>
</p>
