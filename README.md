<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dequaviousthe7th/vanity-wallet-generator/main/.github/readme/banner-dark.png">
    <img alt="Vanity Wallet Generator: Solana addresses that start or end the way you want." src="https://raw.githubusercontent.com/dequaviousthe7th/vanity-wallet-generator/main/.github/readme/banner-light.png" width="100%">
  </picture>
</p>

<p align="center">
  <b>Generate Solana keypairs with a custom prefix or suffix, on your own machine.</b>
</p>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> &nbsp;·&nbsp;
  <a href="https://soltools.net/vanity"><b>SolTools version</b></a> &nbsp;·&nbsp;
  <a href="LICENSE"><b>MIT licence</b></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/dequaviousthe7th/vanity-wallet-generator/main/.github/readme/divider-dark.png">
    <img alt="" src="https://raw.githubusercontent.com/dequaviousthe7th/vanity-wallet-generator/main/.github/readme/divider-light.png" width="100%">
  </picture>
</p>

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
  <sub>Built by <a href="https://khaledjamal.dev"><b>Khaled Jamal</b></a>, known online as Dequavious.</sub>
</p>
