import { padNum } from "./padNumber";

/** "mm:ss", or "h:mm:ss" from an hour up. */
export function formatClock(seconds: number) {
  const s = Math.max(0, seconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  return h > 0
    ? `${h}:${padNum(m)}:${padNum(sec)}`
    : `${padNum(m)}:${padNum(sec)}`;
}
