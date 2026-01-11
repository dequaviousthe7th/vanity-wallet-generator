const BASE58_ALPHABET =
  "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
const BASE58_SET = new Set(BASE58_ALPHABET.split(""));

const CASE_INSENSITIVE_REGEX = /^[1-9A-Za-z]+$/;

export function validatePrefix(prefix: string, caseSensitive: boolean): void {
  if (!prefix || prefix.length === 0) {
    throw new Error("Prefix must be non-empty.");
  }

  if (caseSensitive) {
    for (const char of prefix) {
      if (!BASE58_SET.has(char)) {
        throw new Error(
          `Invalid character "${char}" in prefix. Base58 excludes 0, O, I, and l.`,
        );
      }
    }
    return;
  }

  if (!CASE_INSENSITIVE_REGEX.test(prefix)) {
    throw new Error(
      "Invalid prefix. Use only letters A-Z or a-z and digits 1-9 for case-insensitive matching.",
    );
  }
}

export function normalizePrefix(prefix: string, caseSensitive: boolean): string {
  return caseSensitive ? prefix : prefix.toLowerCase();
}

export function matchesPrefix(
  address: string,
  prefix: string,
  caseSensitive: boolean,
): boolean {
  if (caseSensitive) {
    return address.startsWith(prefix);
  }

  return address.toLowerCase().startsWith(prefix);
}
