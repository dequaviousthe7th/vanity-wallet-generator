# Vanity Solana Address Generator

Generate Solana ed25519 keypairs whose base58-encoded public address starts with a prefix you choose.
This is purely for branding and readability. It does not give any execution advantage.

## Safety notes

- Treat the output keypair file like a private key. Anyone with it controls the wallet.
- The tool never prints the secret key to stdout or stderr.
- `keys/` and checkpoint files are gitignored by default.

## Quick start

```bash
npm install
npm run build
node dist/cli.js --prefix momo --out ./keys/momo.json
```

## Options

- `-p, --prefix <prefix>`: Base58 prefix to match (required).
- `-o, --out <path>`: Output keypair JSON path (default: `keys/<prefix>.json`).
- `-t, --threads <number>`: Worker threads (default: number of CPU cores).
- `--case-insensitive`: Match prefix without case sensitivity.
- `--max-attempts <number>`: Stop after this many attempts (approximate).
- `--max-seconds <number>`: Stop after this many seconds.
- `--silent`: Suppress progress output.
- `--print-address-only`: Print only the matching address on success.
- `--checkpoint <path>`: Write progress checkpoint JSON file.

## Examples

Generate a 4-character prefix:

```bash
node dist/cli.js --prefix momo --out ./keys/momo.json
```

Case-insensitive search:

```bash
node dist/cli.js --prefix MoMo --case-insensitive
```

Print only the address:

```bash
node dist/cli.js --prefix sol --print-address-only
```

Write a checkpoint:

```bash
node dist/cli.js --prefix test --checkpoint ./checkpoint.json
```

## Output format

The keypair is written as a JSON array of 64 integers (32-byte secret + 32-byte public).
This matches the Solana CLI format.

```bash
solana-keygen pubkey ./keys/momo.json
```

## Performance notes

Each extra character increases search time by about 58x on average. Four characters
usually take minutes on a multi-core machine; five can take hours.
