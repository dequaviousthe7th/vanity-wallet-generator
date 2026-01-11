#!/usr/bin/env node
import { Command, InvalidArgumentError } from "commander";
import fs from "fs";
import os from "os";
import path from "path";
import { Worker } from "worker_threads";
import { normalizePrefix, validatePrefix } from "./generator";
import { WorkerConfig, WorkerMessage } from "./types";

type CliOptions = {
  prefix: string;
  out?: string;
  threads: number;
  caseInsensitive?: boolean;
  maxAttempts?: number;
  maxSeconds?: number;
  silent?: boolean;
  printAddressOnly?: boolean;
  checkpoint?: string;
};

const numberFormatter = new Intl.NumberFormat("en-US");

function formatNumber(value: number): string {
  return numberFormatter.format(value);
}

function parsePositiveInt(value: string): number {
  const parsed = Number.parseInt(value, 10);
  if (!Number.isSafeInteger(parsed) || parsed <= 0) {
    throw new InvalidArgumentError("Expected a positive integer.");
  }
  return parsed;
}

function parsePositiveFloat(value: string): number {
  const parsed = Number.parseFloat(value);
  if (!Number.isFinite(parsed) || parsed <= 0) {
    throw new InvalidArgumentError("Expected a positive number.");
  }
  return parsed;
}

function ensureDirectory(filePath: string): void {
  const dir = path.dirname(filePath);
  if (dir && dir !== ".") {
    fs.mkdirSync(dir, { recursive: true });
  }
}

function writeJsonAtomic(
  filePath: string,
  payload: unknown,
  mode?: number,
): void {
  ensureDirectory(filePath);
  const json = JSON.stringify(payload, null, 2);
  const tmpPath = `${filePath}.tmp`;
  fs.writeFileSync(tmpPath, `${json}\n`, mode ? { mode } : undefined);
  fs.renameSync(tmpPath, filePath);
}

const program = new Command();
program
  .name("vanity-wallet")
  .description("Generate a Solana vanity address")
  .requiredOption("-p, --prefix <prefix>", "Base58 prefix to match")
  .option("-o, --out <path>", "Output keypair JSON path")
  .option(
    "-t, --threads <number>",
    "Number of worker threads",
    parsePositiveInt,
    os.cpus().length,
  )
  .option("--case-insensitive", "Case-insensitive prefix matching", false)
  .option("--max-attempts <number>", "Stop after this many attempts", parsePositiveInt)
  .option("--max-seconds <number>", "Stop after this many seconds", parsePositiveFloat)
  .option("--silent", "Suppress progress output")
  .option("--print-address-only", "Print only the address on success")
  .option("--checkpoint <path>", "Write progress checkpoint JSON file");

function main(): void {
  program.parse(process.argv);
  const options = program.opts<CliOptions>();

  const caseSensitive = !options.caseInsensitive;
  validatePrefix(options.prefix, caseSensitive);
  const searchPrefix = normalizePrefix(options.prefix, caseSensitive);

  const outPath = options.out ?? path.join("keys", `${options.prefix}.json`);
  const threads = options.threads || 1;
  const maxAttempts = options.maxAttempts;
  const maxSeconds = options.maxSeconds;
  const silent = Boolean(options.silent) || Boolean(options.printAddressOnly);

  if (threads < 1) {
    throw new Error("Threads must be at least 1.");
  }

  const startedAt = Date.now();
  const startedAtIso = new Date(startedAt).toISOString();

  const stopBuffer = new SharedArrayBuffer(Int32Array.BYTES_PER_ELEMENT);
  const stopFlag = new Int32Array(stopBuffer);
  const workerPath = path.join(__dirname, "worker.js");

  const reportEvery = 5000;
  const workers: Worker[] = [];
  let totalAttempts = 0;
  let done = false;

  let lastProgressTime = startedAt;
  let lastProgressAttempts = 0;

  let progressTimer: NodeJS.Timeout | null = null;
  let checkpointTimer: NodeJS.Timeout | null = null;
  let maxSecondsTimer: NodeJS.Timeout | null = null;

  function clearTimers(): void {
    if (progressTimer) {
      clearInterval(progressTimer);
      progressTimer = null;
    }
    if (checkpointTimer) {
      clearInterval(checkpointTimer);
      checkpointTimer = null;
    }
    if (maxSecondsTimer) {
      clearTimeout(maxSecondsTimer);
      maxSecondsTimer = null;
    }
  }

  function stopAllWorkers(): void {
    Atomics.store(stopFlag, 0, 1);
    for (const worker of workers) {
      void worker.terminate();
    }
  }

  function logProgress(): void {
    const now = Date.now();
    const elapsedSeconds = (now - startedAt) / 1000;
    const intervalSeconds = (now - lastProgressTime) / 1000 || 1;
    const intervalAttempts = totalAttempts - lastProgressAttempts;
    const rate = Math.round(intervalAttempts / intervalSeconds);
    const line = `Attempts: ${formatNumber(
      totalAttempts,
    )} | Elapsed: ${elapsedSeconds.toFixed(1)}s | Rate: ${formatNumber(rate)}/s`;
    console.log(line);
    lastProgressTime = now;
    lastProgressAttempts = totalAttempts;
  }

  function writeCheckpoint(): void {
    if (!options.checkpoint) {
      return;
    }
    const payload = {
      startedAt: startedAtIso,
      totalAttempts,
      elapsedSeconds: Math.floor((Date.now() - startedAt) / 1000),
      prefix: options.prefix,
      caseSensitive,
    };
    writeJsonAtomic(options.checkpoint, payload);
  }

  function finalizeSuccess(address: string, secretKey: Uint8Array): void {
    if (done) {
      return;
    }
    done = true;
    clearTimers();
    stopAllWorkers();

    writeJsonAtomic(outPath, Array.from(secretKey), 0o600);

    const elapsedSeconds = (Date.now() - startedAt) / 1000;
    if (options.printAddressOnly) {
      process.stdout.write(`${address}\n`);
      return;
    }

    console.log(`Found address: ${address}`);
    console.log(`Wrote keypair to: ${outPath}`);
    console.log(`Total attempts: ${formatNumber(totalAttempts)}`);
    console.log(`Elapsed: ${elapsedSeconds.toFixed(1)}s`);
  }

  function finalizeFailure(reason: string): void {
    if (done) {
      return;
    }
    done = true;
    clearTimers();
    stopAllWorkers();
    const elapsedSeconds = (Date.now() - startedAt) / 1000;
    console.error(reason);
    console.error(`Total attempts: ${formatNumber(totalAttempts)}`);
    console.error(`Elapsed: ${elapsedSeconds.toFixed(1)}s`);
    process.exitCode = 1;
  }

  function handleMessage(message: WorkerMessage): void {
    if (done) {
      return;
    }
    if (message.type === "progress") {
      totalAttempts += message.attempts;
      if (maxAttempts && totalAttempts >= maxAttempts) {
        finalizeFailure(`Reached max attempts (${formatNumber(maxAttempts)}).`);
      }
      return;
    }

    totalAttempts += message.attempts;
    finalizeSuccess(message.address, message.secretKey);
  }

  function handleSignal(signal: NodeJS.Signals): void {
    if (done) {
      return;
    }
    done = true;
    clearTimers();
    Atomics.store(stopFlag, 0, 1);
    process.exit(signal === "SIGINT" ? 130 : 143);
  }

  if (!silent) {
    console.log(
      `Searching for prefix "${options.prefix}" with ${threads} thread(s)...`,
    );
  }

  if (!silent) {
    progressTimer = setInterval(logProgress, 1000);
  }

  if (options.checkpoint) {
    writeCheckpoint();
    checkpointTimer = setInterval(writeCheckpoint, 5000);
  }

  if (maxSeconds) {
    maxSecondsTimer = setTimeout(() => {
      finalizeFailure(`Reached max seconds (${maxSeconds}).`);
    }, maxSeconds * 1000);
  }

  process.on("SIGINT", () => handleSignal("SIGINT"));
  process.on("SIGTERM", () => handleSignal("SIGTERM"));

  for (let index = 0; index < threads; index += 1) {
    const workerConfig: WorkerConfig = {
      prefix: searchPrefix,
      caseSensitive,
      reportEvery,
      stopBuffer,
    };
    const worker = new Worker(workerPath, { workerData: workerConfig });
    workers.push(worker);
    worker.on("message", (message: WorkerMessage) => handleMessage(message));
    worker.on("error", (error: Error) => {
      finalizeFailure(`Worker error: ${error.message}`);
    });
    worker.on("exit", (code) => {
      if (!done && code !== 0) {
        finalizeFailure(`Worker exited with code ${code}.`);
      }
    });
  }
}

try {
  main();
} catch (error) {
  const message = error instanceof Error ? error.message : String(error);
  console.error(message);
  process.exit(1);
}
