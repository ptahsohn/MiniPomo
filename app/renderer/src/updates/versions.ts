import { getFromStorage, saveToStorage } from "utils";

const KEY = "lastVersion";

/** Compares dotted versions number by number: 1.10.0 is newer than 1.9.0. */
export function isNewer(a: string, b: string): boolean {
  const parse = (v: string) =>
    v.split(".").map((n) => parseInt(n, 10) || 0);
  const [x, y] = [parse(a), parse(b)];
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const difference = (x[i] ?? 0) - (y[i] ?? 0);
    if (difference !== 0) return difference > 0;
  }
  return false;
}

export type WhatsNew = {
  /** Unknown when updating from 1.12.0 or older, which didn't record it. */
  from: string | null;
  to: string;
};

/**
 * What to show when the app opens: the versions if this one is newer than the
 * last one seen, or null on a first install and when nothing changed.
 */
export function whatsNew(
  current: string,
  last: string | undefined,
  firstRun: boolean
): WhatsNew | null {
  if (!last) return firstRun ? null : { from: null, to: current };
  return isNewer(current, last) ? { from: last, to: current } : null;
}

export const lastSeenVersion = (): string | undefined =>
  getFromStorage(KEY);

export const rememberVersion = (version: string) =>
  saveToStorage(KEY, version);
