export type WorkerConfig = {
  prefix?: string;
  suffix?: string;
  caseSensitive: boolean;
  reportEvery: number;
  stopBuffer: SharedArrayBuffer;
};

export type WorkerProgressMessage = {
  type: "progress";
  attempts: number;
};

export type WorkerFoundMessage = {
  type: "found";
  address: string;
  secretKey: Uint8Array;
  attempts: number;
};

export type WorkerMessage = WorkerProgressMessage | WorkerFoundMessage;
