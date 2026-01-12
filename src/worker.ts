import { Keypair } from "@solana/web3.js";
import { parentPort, workerData } from "worker_threads";
import { matchesPrefixSuffix } from "./generator";
import { WorkerConfig, WorkerFoundMessage, WorkerProgressMessage } from "./types";

if (!parentPort) {
  throw new Error("Worker must be started with a parent port.");
}

const { prefix, suffix, caseSensitive, reportEvery, stopBuffer } =
  workerData as WorkerConfig;
const stopFlag = new Int32Array(stopBuffer);

let sinceLastReport = 0;
let found = false;

while (true) {
  if (Atomics.load(stopFlag, 0) === 1) {
    break;
  }

  const keypair = Keypair.generate();
  const address = keypair.publicKey.toBase58();
  sinceLastReport += 1;

  if (matchesPrefixSuffix(address, prefix, suffix, caseSensitive)) {
    Atomics.store(stopFlag, 0, 1);
    const foundMessage: WorkerFoundMessage = {
      type: "found",
      address,
      secretKey: keypair.secretKey,
      attempts: sinceLastReport,
    };
    parentPort.postMessage(foundMessage);
    found = true;
    break;
  }

  if (sinceLastReport >= reportEvery) {
    const progressMessage: WorkerProgressMessage = {
      type: "progress",
      attempts: sinceLastReport,
    };
    parentPort.postMessage(progressMessage);
    sinceLastReport = 0;
  }
}

if (!found && sinceLastReport > 0) {
  const progressMessage: WorkerProgressMessage = {
    type: "progress",
    attempts: sinceLastReport,
  };
  parentPort.postMessage(progressMessage);
}
