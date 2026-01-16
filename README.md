# Vanity Solana Address Generator

A high-performance tool for generating Solana ed25519 keypairs with custom vanity addresses. Generate wallet addresses that start with a specific prefix, end with a suffix, or both.

## Features

- **Prefix & Suffix Matching** - Generate addresses starting with, ending with, or containing specific patterns
- **Multi-threaded** - Parallel keypair generation utilizing all CPU cores
- **Dual Implementation** - Rust (recommended) for speed, Node.js for flexibility
- **Case-insensitive Mode** - Optional case-insensitive pattern matching
- **Wallet Compatible** - Output formats compatible with Solana CLI and Phantom wallet
- **Secure by Design** - Secret keys never printed to stdout/stderr
- **Progress Tracking** - Real-time generation rate and attempt counter
- **Checkpoint Support** - Resume interrupted searches

## Requirements

### Rust (Recommended)
- Rust 1.70+ with Cargo

### Node.js (Alternative)
- Node.js 18+
- npm or yarn

## Installation

### Rust (Recommended)

```bash
git clone https://github.com/dequavious/vanity-wallet-generator.git
cd vanity-wallet-generator

# Build optimized release binary
cargo build --release --manifest-path rust/Cargo.toml
```

### Node.js

```bash
git clone https://github.com/dequavious/vanity-wallet-generator.git
cd vanity-wallet-generator

npm install
npm run build
```

## Quick Start

### Using Rust (Recommended)

```bash
# Generate address starting with "momo"
cargo run --release --manifest-path rust/Cargo.toml -- --prefix momo

# Generate address ending with "sol"
cargo run --release --manifest-path rust/Cargo.toml -- --suffix sol

# Generate address with both prefix and suffix
cargo run --release --manifest-path rust/Cargo.toml -- --prefix mo --suffix sol
```

### Using Node.js

```bash
# Generate address starting with "momo"
node dist/cli.js --prefix momo

# Generate address ending with "sol"
node dist/cli.js --suffix sol

# Generate address with both prefix and suffix
node dist/cli.js --prefix mo --suffix sol
```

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

### Custom Thread Count

```bash
# Rust
cargo run --release --manifest-path rust/Cargo.toml -- --prefix test --threads 8

# Node.js
node dist/cli.js --prefix test --threads 8
```

### Scripting Mode

```bash
# Output only the address (useful for scripts)
cargo run --release --manifest-path rust/Cargo.toml -- --prefix sol --print-address-only --silent
```

## Output Files

For each generated keypair, two files are created:

### JSON Keypair (`keys/<name>.json`)

Solana CLI compatible format - 64-byte array (32-byte secret + 32-byte public key):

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

## Importing to Phantom Wallet

1. Open the generated `keys/<name>.base58` file
2. Copy the Base58 string
3. Open Phantom wallet
4. Navigate to **Settings** > **Manage Accounts** > **Add/Connect Wallet**
5. Select **Import Private Key**
6. Paste the Base58 string

## Performance

The Rust implementation is significantly faster than Node.js and is recommended for longer patterns.

### Expected Search Times

| Pattern Length | Approximate Time* |
|---------------|-------------------|
| 1 character | < 1 second |
| 2 characters | < 1 second |
| 3 characters | ~4 seconds |
| 4 characters | ~4 minutes |
| 5 characters | ~3-4 hours |
| 6 characters | ~8-10 days |

*Times based on 8-core CPU. Each additional character increases search time by ~58x (Base58 alphabet size).

### Optimization Tips

- Use the Rust implementation for patterns longer than 3 characters
- Increase thread count with `--threads` for better CPU utilization
- Use `--case-insensitive` to reduce search time (matches more addresses)
- Keep prefixes short - 3-4 characters is practical for most use cases

## Valid Characters

Solana addresses use Base58 encoding. Valid characters are:

```
123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz
```

**Excluded characters:** `0` (zero), `O` (uppercase o), `I` (uppercase i), `l` (lowercase L)

## Security

- **Secret keys are never logged** to stdout or stderr
- Output files are created with **restricted permissions** (owner read/write only)
- The `keys/` directory is gitignored by default
- Uses cryptographically secure random number generation
- Atomic file writes prevent partial file corruption

### Security Best Practices

1. **Treat generated files as sensitive** - Anyone with access controls the wallet
2. **Store keys securely** - Use encrypted storage for production wallets
3. **Backup your keys** - The generated files are your only copy
4. **Verify before funding** - Always verify the address before sending funds

## Project Structure

```
vanity-wallet-generator/
├── rust/                    # Rust implementation (recommended)
│   ├── Cargo.toml
│   └── src/main.rs
├── src/                     # TypeScript implementation
│   ├── cli.ts
│   ├── worker.ts
│   ├── generator.ts
│   └── types.ts
├── dist/                    # Compiled Node.js output
├── keys/                    # Generated keypairs (gitignored)
├── package.json
├── tsconfig.json
└── README.md
```

## Tech Stack

### Rust Implementation
- **ed25519-dalek** - Ed25519 cryptography
- **clap** - Command-line argument parsing
- **bs58** - Base58 encoding
- **rand** - Cryptographic random number generation

### Node.js Implementation
- **@solana/web3.js** - Solana keypair generation
- **commander** - CLI argument parsing
- **bs58** - Base58 encoding
- **TypeScript** - Type-safe development

## License

MIT License - see [LICENSE](LICENSE) for details.

## Author

**Dequavious**

---

**Disclaimer:** This tool generates vanity addresses for branding and recognizability purposes only. Vanity addresses provide no cryptographic or execution advantages. Always follow security best practices when handling cryptocurrency private keys.
