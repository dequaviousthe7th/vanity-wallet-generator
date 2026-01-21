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

Vanity Wallet Generator is a high-performance CLI tool for generating Solana ed25519 keypairs with custom vanity addresses. Create wallet addresses that start with a specific prefix, end with a suffix, or both — perfect for branding, recognizability, or personalization.

### Key Features

| Feature | Description |
|---------|-------------|
| **Prefix & Suffix Matching** | Generate addresses starting with, ending with, or containing specific patterns |
| **Multi-threaded Execution** | Parallel keypair generation utilizing all CPU cores |
| **Dual Implementation** | Rust (recommended) for speed, Node.js for flexibility |
| **Case-insensitive Mode** | Optional case-insensitive pattern matching for faster results |
| **Wallet Compatible** | Output formats compatible with Solana CLI and Phantom wallet |
| **Secure by Design** | Secret keys never printed to stdout/stderr |
| **Progress Tracking** | Real-time generation rate and attempt counter |
| **Checkpoint Support** | Resume interrupted searches seamlessly |

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                     VANITY WALLET GENERATOR                             │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │                      CLI INTERFACE                           │     │
│    │              (Rust: clap / Node.js: commander)               │     │
│    └────────────────────────┬─────────────────────────────────────┘     │
│                             │                                           │
│                             ▼                                           │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │                    THREAD POOL MANAGER                       │     │
│    │                 (Parallel Worker Threads)                    │     │
│    │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐          │     │
│    │  │ Worker  │  │ Worker  │  │ Worker  │  │ Worker  │  ...     │     │
│    │  │   #1    │  │   #2    │  │   #3    │  │   #n    │          │     │
│    │  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘         │      │
│    └───────┼────────────┼───────────┼────────────┼───────────────┘      │
│            │            │           │            │                      │
│            ▼            ▼           ▼            ▼                      │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │                   KEYPAIR GENERATOR                          │     │
│    │         (ed25519-dalek / @solana/web3.js)                    │     │
│    │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐           │     │
│    │  │   Random    │  │  Ed25519    │  │   Base58    │           │     │
│    │  │   Seed      │──│  Keypair    │──│   Encode    │           │     │
│    │  └─────────────┘  └─────────────┘  └─────────────┘           │     │
│    └────────────────────────┬─────────────────────────────────────┘     │
│                             │                                           │
│                             ▼                                           │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │                   PATTERN MATCHER                            │     │
│    │           (Prefix / Suffix / Case-insensitive)               │     │
│    └────────────────────────┬─────────────────────────────────────┘     │
│                             │                                           │
│                             ▼                                           │
│    ┌──────────────────────────────────────────────────────────────┐     │
│    │                    OUTPUT HANDLER                            │     │
│    │            (JSON Keypair / Base58 Private Key)               │     │
│    └──────────────────────────────────────────────────────────────┘     │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Quick Start

### Prerequisites

| Requirement | Version | Notes |
|-------------|---------|-------|
| **Rust** | 1.70+ | Recommended for performance |
| **Node.js** | 18+ | Alternative implementation |
| **npm** | - | For Node.js installation |

### Installation

**Rust (Recommended)**

```bash
# Clone the repository
git clone https://github.com/dequaviousthe7th/vanity-wallet-generator.git
cd vanity-wallet-generator

# Build optimized release binary
cargo build --release --manifest-path rust/Cargo.toml
```

**Node.js**

```bash
# Clone the repository
git clone https://github.com/dequaviousthe7th/vanity-wallet-generator.git
cd vanity-wallet-generator

# Install dependencies and build
npm install
npm run build
```

### Running

```bash
# Rust - Generate address starting with "momo"
cargo run --release --manifest-path rust/Cargo.toml -- --prefix momo

# Node.js - Generate address starting with "momo"
node dist/cli.js --prefix momo
```

---

## Usage Examples

### Basic Prefix Match

```bash
# Rust
cargo run --release --manifest-path rust/Cargo.toml -- --prefix DEQ

# Node.js
node dist/cli.js --prefix DEQ
```

### Suffix Match

```bash
# Rust
cargo run --release --manifest-path rust/Cargo.toml -- --suffix pump

# Node.js
node dist/cli.js --suffix pump
```

### Combined Prefix + Suffix

```bash
# Rust
cargo run --release --manifest-path rust/Cargo.toml -- --prefix mo --suffix sol --out ./keys/mo_sol.json

# Node.js
node dist/cli.js --prefix mo --suffix sol --out ./keys/mo_sol.json
```

### Case-Insensitive Matching

```bash
# Rust
cargo run --release --manifest-path rust/Cargo.toml -- --prefix MoMo --case-insensitive

# Node.js
node dist/cli.js --prefix MoMo --case-insensitive
```

### Scripting Mode

```bash
# Output only the address (useful for scripts)
cargo run --release --manifest-path rust/Cargo.toml -- --prefix sol --print-address-only --silent
```

---

## Command Line Options

| Option | Description | Default |
|--------|-------------|---------|
| `-p, --prefix <prefix>` | Base58 prefix to match | - |
| `-s, --suffix <suffix>` | Base58 suffix to match | - |
| `-o, --out <path>` | Output keypair JSON path | `keys/<name>.json` |
| `--out-base58 <path>` | Output Base58 private key path | `keys/<name>.base58` |
| `-t, --threads <n>` | Number of worker threads | CPU core count |
| `--case-insensitive` | Match without case sensitivity | false |
| `--max-attempts <n>` | Stop after n attempts | unlimited |
| `--max-seconds <n>` | Stop after n seconds | unlimited |
| `--silent` | Suppress progress output | false |
| `--print-address-only` | Print only the matching address | false |
| `--checkpoint <path>` | Write progress checkpoint file | - |

---

## Performance

The Rust implementation is significantly faster than Node.js and is recommended for longer patterns.

### Expected Search Times

| Pattern Length | Approximate Time* | Difficulty |
|---------------|-------------------|------------|
| 1 character | < 1 second | Trivial |
| 2 characters | < 1 second | Easy |
| 3 characters | ~4 seconds | Moderate |
| 4 characters | ~4 minutes | Challenging |
| 5 characters | ~3-4 hours | Difficult |
| 6 characters | ~8-10 days | Very Difficult |

*Times based on 8-core CPU. Each additional character increases search time by ~58x (Base58 alphabet size).

### Optimization Tips

| Tip | Impact |
|-----|--------|
| Use Rust implementation | 10-50x faster than Node.js |
| Increase thread count | Linear scaling with cores |
| Use `--case-insensitive` | ~2x faster matching |
| Keep prefixes short | 3-4 characters is practical |

---

## Output Files

### JSON Keypair (`keys/<name>.json`)

Solana CLI compatible format — 64-byte array (32-byte secret + 32-byte public key):

```json
[81, 80, 150, 158, ... ]
```

Verify with Solana CLI:

```bash
solana-keygen pubkey ./keys/momo.json
```

### Base58 Private Key (`keys/<name>.base58`)

Single-line Base58-encoded private key for wallet imports:

```
2dJ12AAYPzWdic4GWz9w4vAe3K1VvJZTCiE7M2Pa26Sq...
```

---

## Importing to Phantom Wallet

1. Open the generated `keys/<name>.base58` file
2. Copy the Base58 string
3. Open Phantom wallet
4. Navigate to **Settings** → **Manage Accounts** → **Add/Connect Wallet**
5. Select **Import Private Key**
6. Paste the Base58 string

---

## Valid Characters

Solana addresses use Base58 encoding. Valid characters are:

```
123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz
```

**Excluded characters:** `0` (zero), `O` (uppercase o), `I` (uppercase i), `l` (lowercase L)

---

## Project Structure

```
vanity-wallet-generator/
├── rust/                    # Rust implementation (recommended)
│   ├── Cargo.toml           # Rust dependencies
│   └── src/
│       └── main.rs          # Main entry point
│
├── src/                     # TypeScript implementation
│   ├── cli.ts               # CLI entry point
│   ├── worker.ts            # Worker thread logic
│   ├── generator.ts         # Keypair generation
│   └── types.ts             # Type definitions
│
├── dist/                    # Compiled Node.js output
├── keys/                    # Generated keypairs (gitignored)
├── package.json             # Node.js dependencies
├── tsconfig.json            # TypeScript configuration
└── README.md
```

---

## Tech Stack

| Category | Rust | Node.js |
|----------|------|---------|
| **Cryptography** | ed25519-dalek | @solana/web3.js |
| **CLI Parsing** | clap | commander |
| **Base58** | bs58 | bs58 |
| **Random** | rand (CSPRNG) | crypto |
| **Threading** | rayon | worker_threads |

---

## Security

- **Secret keys are never logged** to stdout or stderr
- Output files are created with **restricted permissions** (owner read/write only)
- The `keys/` directory is gitignored by default
- Uses cryptographically secure random number generation
- Atomic file writes prevent partial file corruption

### Security Best Practices

| Practice | Description |
|----------|-------------|
| **Treat files as sensitive** | Anyone with access controls the wallet |
| **Store keys securely** | Use encrypted storage for production wallets |
| **Backup your keys** | The generated files are your only copy |
| **Verify before funding** | Always verify the address before sending funds |
| **Use dedicated machine** | Generate keys on a secure, offline machine |

---

## Troubleshooting

### Build Errors (Rust)

```bash
# Update Rust toolchain
rustup update stable

# Clean and rebuild
cargo clean --manifest-path rust/Cargo.toml
cargo build --release --manifest-path rust/Cargo.toml
```

### Invalid Character Error

Ensure your prefix/suffix only contains valid Base58 characters. The following are **not allowed**: `0`, `O`, `I`, `l`

### Slow Performance

- Use the Rust implementation instead of Node.js
- Increase thread count: `--threads 16`
- Consider using `--case-insensitive` for faster matching
- Keep patterns to 4 characters or fewer

---

## Disclaimer

This software is provided for **educational and personal use only**. Vanity addresses are for branding and recognizability purposes — they provide no cryptographic or execution advantages.

- Generated keys are your sole responsibility
- Always verify addresses before sending funds
- Never share your private keys
- Store keys securely and create backups

**The creators are not liable for any losses incurred through the use of this software.**

---

## License

MIT License — See [LICENSE](LICENSE) for details.

---

<p align="center">
  <b>Built by Dequavious</b>
</p>
