# Vanity Wallet Generator

A high-performance CLI tool for generating Solana keypairs with custom vanity addresses. Includes both a Rust (recommended) and Node.js implementation.

Generate wallet addresses that start with a specific prefix, end with a suffix, or both.

## Quick Start

### Rust (Recommended)

```bash
git clone https://github.com/dequaviousthe7th/vanity-wallet-generator.git
cd vanity-wallet-generator
cargo build --release --manifest-path rust/Cargo.toml

# Generate address starting with "DEQ"
cargo run --release --manifest-path rust/Cargo.toml -- --prefix DEQ
```

### Node.js

```bash
npm install && npm run build

# Generate address starting with "DEQ"
node dist/cli.js --prefix DEQ
```

## Usage

```bash
# Prefix match
--prefix DEQ

# Suffix match
--suffix pump

# Combined prefix + suffix
--prefix mo --suffix sol --out ./keys/mo_sol.json

# Case-insensitive (faster)
--prefix MoMo --case-insensitive

# Scripting mode
--prefix sol --print-address-only --silent
```

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `-p, --prefix <prefix>` | Base58 prefix to match | - |
| `-s, --suffix <suffix>` | Base58 suffix to match | - |
| `-o, --out <path>` | Output keypair JSON path | `keys/<name>.json` |
| `--out-base58 <path>` | Output Base58 private key path | `keys/<name>.base58` |
| `-t, --threads <n>` | Worker threads | CPU core count |
| `--case-insensitive` | Case-insensitive matching | false |
| `--max-attempts <n>` | Stop after n attempts | unlimited |
| `--max-seconds <n>` | Stop after n seconds | unlimited |
| `--silent` | Suppress progress output | false |
| `--print-address-only` | Print only the address | false |
| `--checkpoint <path>` | Write progress checkpoint | - |

## Performance

Each additional character increases search time by ~58x (Base58 alphabet size). Rust is 10-50x faster than Node.js.

| Pattern Length | Approx. Time (8-core) |
|----------------|-----------------------|
| 1-2 chars | < 1 second |
| 3 chars | ~4 seconds |
| 4 chars | ~4 minutes |
| 5 chars | ~3-4 hours |
| 6 chars | ~8-10 days |

Use `--case-insensitive` for ~2x faster matching.

## Output

Generates two files per keypair:

- **`keys/<name>.json`** — Solana CLI compatible format (64-byte array)
- **`keys/<name>.base58`** — Base58 private key for wallet imports (e.g. Phantom)

Verify with: `solana-keygen pubkey ./keys/<name>.json`

## Valid Characters

Solana addresses use Base58: `123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz`

Excluded: `0`, `O`, `I`, `l`

## Security

- Secret keys are never printed to stdout/stderr
- Output files have restricted permissions (0600)
- `keys/` directory is gitignored
- Uses cryptographically secure random generation

**Treat generated key files as sensitive. Anyone with access controls the wallet.**

## License

[MIT](LICENSE)

---

Built by Dequavious
