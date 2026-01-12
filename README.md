# Vanity Solana Address Generator

Generate Solana ed25519 keypairs whose base58 public address starts with a prefix, ends with a suffix,
or both. This is for branding/recognizability only and provides no execution advantage.

## Safety notes

- Treat generated files like private keys. Anyone with them controls the wallet.
- The tool never prints the secret key to stdout/stderr.
- `keys/`, base58 outputs, and checkpoints are gitignored by default.

## Outputs

For every match the generator writes:

1) JSON keypair (Solana CLI format, 64 integers)
2) Base58 private key string (for Phantom import)

Example:

- `keys/momo.json`
- `keys/momo.base58`

## Quick start (Node)

```bash
npm install
npm run build
node dist/cli.js --prefix momo --out ./keys/momo.json
```

## Options (Node)

- `-p, --prefix <prefix>`: Base58 prefix to match.
- `-s, --suffix <suffix>`: Base58 suffix to match.
- `-o, --out <path>`: Output keypair JSON path (default: `keys/<prefix|suffix>.json`).
- `--out-base58 <path>`: Output base58 private key path (default: `keys/<name>.base58`).
- `-t, --threads <number>`: Worker threads (default: number of CPU cores).
- `--case-insensitive`: Match prefix/suffix without case sensitivity.
- `--max-attempts <number>`: Stop after this many attempts (approximate).
- `--max-seconds <number>`: Stop after this many seconds.
- `--silent`: Suppress progress output.
- `--print-address-only`: Print only the matching address on success.
- `--checkpoint <path>`: Write progress checkpoint JSON file.

## Examples (Node)

Prefix match:

```bash
node dist/cli.js --prefix momo
```

Suffix match:

```bash
node dist/cli.js --suffix sol
```

Prefix + suffix:

```bash
node dist/cli.js --prefix mo --suffix sol --out ./keys/mo_sol.json
```

Case-insensitive:

```bash
node dist/cli.js --prefix MoMo --case-insensitive
```

Print only the address:

```bash
node dist/cli.js --prefix sol --print-address-only
```

## Faster option (Rust)

The Rust version is much faster for long prefixes.

Build and run from repo root:

```bash
cargo run --release --manifest-path rust/Cargo.toml -- --prefix momo
```

Same flags as Node:

```bash
cargo run --release --manifest-path rust/Cargo.toml -- --prefix mo --suffix sol --threads 8
```

## Importing into Phantom

1) Open `keys/<name>.base58`.
2) Copy the base58 string.
3) Phantom -> Settings -> Manage Accounts -> Add/Connect Wallet -> Import Private Key.

## Output format

The JSON keypair is a 64-integer array (32-byte secret + 32-byte public):

```bash
solana-keygen pubkey ./keys/momo.json
```

## Performance notes

Each extra character increases search time by ~58x on average. Four characters
usually take minutes on a multi-core machine; five can take hours.

---

**Built by Dequavious**
