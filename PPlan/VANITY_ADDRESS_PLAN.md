# Vanity Solana Address Generator - Implementation Plan

## Overview

Generate Solana ed25519 keypairs whose base58-encoded public address starts with a specified prefix (e.g., `momo`). This is purely for branding/recognizability—vanity addresses provide **zero execution advantage**.

---

## Threat Model & Safety Rules

### Threats

| Threat | Mitigation |
|--------|------------|
| Secret key leaked to console | Never print secretKey; only print public address |
| Secret key committed to git | `.gitignore` blocks `keys/`, `*.json` in keys, checkpoints |
| Secret key in memory after use | Workers terminate immediately after match; main process writes once and exits |
| Weak randomness | Use `crypto.randomBytes()` via `@solana/web3.js` / `tweetnacl` (uses Node's CSPRNG) |
| Timing attacks | Not applicable—offline generation, no network |
| Malicious dependencies | Minimal deps: `@solana/web3.js`, `commander`, `bs58` (all widely audited) |

### Safety Rules (Enforced in Code)

1. **NEVER** log, print, or expose the 32-byte secret or 64-byte keypair to stdout/stderr
2. **NEVER** write keypair to a path outside user-specified `--out`
3. **ALWAYS** gitignore `keys/` directory and checkpoint files
4. **WARN** user in README about protecting generated files
5. **EXIT** immediately on SIGINT to avoid partial writes

---

## Approach Options

### Option A: Node.js + TypeScript + worker_threads

| Pros | Cons |
|------|------|
| Fast iteration, easy to run | ~30-50% slower than pure Rust for ed25519 ops |
| Native worker_threads for parallelism | V8 overhead |
| `@solana/web3.js` ensures Solana-compatible output | |
| User already has Node installed | |

### Option B: Rust + rayon

| Pros | Cons |
|------|------|
| 2-3x faster keypair generation | Requires Rust toolchain install |
| Native threading via rayon | Longer compile time |
| | User requested Node/TS preferred |

### Decision: **Node.js + TypeScript**

Rationale:
- User preference for Node/TS
- Easier to modify/extend
- Performance difference acceptable for typical 4-5 char prefixes (minutes vs seconds)
- If user needs 6+ char prefixes, can add Rust later

---

## Performance Notes

### What Makes It Faster

1. **Parallelism**: Spawn `os.cpus().length` workers; each generates keypairs independently
2. **Minimal work per attempt**: Generate keypair → encode pubkey → check prefix → repeat
3. **Early termination**: First match broadcasts to all workers via `parentPort.postMessage`
4. **No I/O in hot loop**: Only final match writes to disk

### What Makes It Slower

1. **Longer prefixes**: Each additional character = ~58x more attempts (base58 alphabet size)
2. **Case-sensitive matching**: Reduces valid matches vs case-insensitive
3. **JavaScript overhead**: ~2-3x slower than native Rust ed25519

### Expected Difficulty

| Prefix Length | Expected Attempts | Time @ 50k/sec |
|---------------|-------------------|----------------|
| 1 char | ~58 | <1 sec |
| 2 chars | ~3,364 | <1 sec |
| 3 chars | ~195,112 | ~4 sec |
| 4 chars | ~11,316,496 | ~4 min |
| 5 chars | ~656,356,768 | ~3.6 hrs |
| 6 chars | ~38 billion | ~8.8 days |

*Note: "momo" = 4 chars = expect ~4 minutes average on 8-core machine*

---

## Output Files & Formats

### Keypair JSON (`--out ./keys/momo.json`)

Solana CLI-compatible format: array of 64 bytes (32-byte secret + 32-byte public)

```json
[
  12, 34, 56, ... (64 integers 0-255)
]
```

This format works with:
- `solana-keygen pubkey ./keys/momo.json`
- `solana transfer --keypair ./keys/momo.json ...`
- Anchor/web3.js `Keypair.fromSecretKey()`

### Checkpoint JSON (`--checkpoint ./checkpoint.json`)

```json
{
  "startedAt": "2024-01-10T12:00:00Z",
  "totalAttempts": 5000000,
  "elapsedSeconds": 100,
  "prefix": "momo",
  "caseSensitive": true
}
```

---

## File Structure

```
vanity-wallet-generator/
├── PPlan/
│   └── VANITY_ADDRESS_PLAN.md    # This file
├── src/
│   ├── cli.ts                    # CLI entry point
│   ├── worker.ts                 # Worker thread logic
│   ├── generator.ts              # Keypair generation + prefix check
│   └── types.ts                  # Shared types
├── keys/                         # Default output (gitignored)
├── .gitignore
├── package.json
├── tsconfig.json
└── README.md
```

---

## Validation Checklist

Before considering implementation complete:

- [ ] `npm run build` succeeds with no errors
- [ ] `node dist/cli.js --prefix a --out ./keys/test.json` finds address quickly
- [ ] Generated keypair JSON is exactly 64 integers
- [ ] `solana-keygen pubkey ./keys/test.json` outputs matching address (if Solana CLI installed)
- [ ] Address starts with specified prefix (verified manually and via code)
- [ ] Secret key NEVER appears in stdout/stderr
- [ ] `keys/` directory is in `.gitignore`
- [ ] Ctrl+C terminates cleanly without orphan workers
- [ ] `--threads 1` works (single-threaded mode)
- [ ] `--max-seconds` and `--max-attempts` limits work
- [ ] `--silent` suppresses progress output
- [ ] `--print-address-only` outputs only the address
- [ ] README has install/run/import instructions

---

## Implementation Order

1. Create `package.json` with dependencies
2. Create `tsconfig.json` for TypeScript
3. Create `.gitignore`
4. Implement `src/types.ts` (shared interfaces)
5. Implement `src/generator.ts` (keypair + prefix check)
6. Implement `src/worker.ts` (worker thread)
7. Implement `src/cli.ts` (main CLI)
8. Create `README.md`
9. Build and test
10. Verify with checklist
