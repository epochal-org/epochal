// Encodings the API uses on the wire: instants as RFC 3339, durations as `90s` or `1h30m`, ids as
// one path segment, bytes as base64.
import { InvalidArgumentError } from "./errors.js";

/**
 * An instant: a `Date`, an ISO 8601 string with an offset (`2025-03-12T14:00:00Z`), or a day
 * (`"YYYY-MM-DD"`). As an `asOf`, a day means its last second, 23:59:59 UTC, as the API reads one;
 * as `publishedAfter` or `publishedBefore`, its first.
 */
export type Instant = Date | string;

/** Bytes: a `Uint8Array`, or a string sent as UTF-8. */
export type Bytes = Uint8Array | string;

/** An instant in whole seconds since the epoch and the microseconds past them. */
interface Exact {
  seconds: number;
  micros: number;
}

const DAY = /^(\d{4})-(\d{2})-(\d{2})$/;
const DATETIME =
  /^(\d{4})-(\d{2})-(\d{2})[Tt ](\d{2}):(\d{2})(?::(\d{2})(?:[.,](\d+))?)?(?:([Zz])|([+-])(\d{2})(?::?(\d{2}))?)?$/;

function utc(
  year: number,
  month: number,
  day: number,
  hour = 0,
  minute = 0,
  second = 0,
): number | null {
  if (month < 1 || month > 12 || day < 1 || day > 31) return null;
  if (hour > 23 || minute > 59 || second > 59) return null;
  const date = new Date(0);
  date.setUTCFullYear(year, month - 1, day);
  date.setUTCHours(hour, minute, second, 0);
  return date.getUTCDate() === day ? date.getTime() : null;
}

function parse(text: string, dayEnd: boolean): Exact | "naive" | null {
  const day = DAY.exec(text);
  if (day) {
    const [y, m, d] = day.slice(1, 4).map(Number) as [number, number, number];
    const ms = dayEnd ? utc(y, m, d, 23, 59, 59) : utc(y, m, d);
    return ms === null ? null : { seconds: ms / 1000, micros: 0 };
  }
  const match = DATETIME.exec(text);
  if (!match) return null;
  const [, y, mo, d, h, mi, s, frac, z, sign, oh, om] = match;
  const ms = utc(Number(y), Number(mo), Number(d), Number(h), Number(mi), Number(s ?? 0));
  if (ms === null) return null;
  if (!z && !sign) return "naive";
  let offset = 0;
  if (sign) {
    const hours = Number(oh);
    const minutes = Number(om ?? 0);
    if (hours > 23 || minutes > 59) return null;
    offset = (sign === "-" ? -1 : 1) * (hours * 60 + minutes) * 60;
  }
  const micros = Number((frac ?? "").slice(0, 6).padEnd(6, "0"));
  return { seconds: ms / 1000 - offset, micros };
}

function exact(value: Instant, dayEnd: boolean): Exact {
  if (value instanceof Date) {
    const ms = value.getTime();
    if (Number.isNaN(ms)) throw new InvalidArgumentError("the Date is invalid");
    const seconds = Math.floor(ms / 1000);
    return { seconds, micros: (ms - seconds * 1000) * 1000 };
  }
  if (typeof value !== "string") {
    throw new InvalidArgumentError(`${String(value)} is not a Date or an ISO 8601 string`);
  }
  const parsed = parse(value, dayEnd);
  if (parsed === "naive") {
    throw new InvalidArgumentError(`${JSON.stringify(value)} has no time zone; add Z or an offset`);
  }
  if (parsed === null) throw new InvalidArgumentError(`${JSON.stringify(value)} is not an ISO 8601 instant`);
  return parsed;
}

function pad(n: number, width: number): string {
  return String(n).padStart(width, "0");
}

function format({ seconds, micros }: Exact, withMicros: boolean): string {
  const d = new Date(seconds * 1000);
  const date = `${pad(d.getUTCFullYear(), 4)}-${pad(d.getUTCMonth() + 1, 2)}-${pad(d.getUTCDate(), 2)}`;
  const time = `${pad(d.getUTCHours(), 2)}:${pad(d.getUTCMinutes(), 2)}:${pad(d.getUTCSeconds(), 2)}`;
  return `${date}T${time}${withMicros && micros ? `.${pad(micros, 6)}` : ""}Z`;
}

/** `value` as a `Date`; a day is its first second, or its last with `dayEnd`. */
export function instant(value: Instant, dayEnd = false): Date {
  const { seconds, micros } = exact(value, dayEnd);
  return new Date(seconds * 1000 + Math.floor(micros / 1000));
}

/** `Accept-Datetime`: RFC 3339 in whole seconds, UTC; a day is its last second. */
export function instantHeader(value: Instant): string {
  return format(exact(value, true), false);
}

/** A body field: RFC 3339 in UTC, to the microsecond given; a day is its first second. */
export function instantParam(value: Instant): string {
  return format(exact(value, false), true);
}

/** An instant the API sent, which must carry an offset. */
export function parseInstant(text: unknown): Date {
  const parsed = typeof text === "string" && !DAY.test(text) ? parse(text, false) : null;
  if (parsed === null || parsed === "naive") throw new TypeError(`${JSON.stringify(text)} is not an instant with an offset`);
  return new Date(parsed.seconds * 1000 + Math.floor(parsed.micros / 1000));
}

/** `value` in whole seconds, which may be zero or negative; anything else is refused. */
export function seconds(value: number, name: string): number {
  if (typeof value !== "number" || !Number.isInteger(value)) {
    throw new InvalidArgumentError(`${name} ${String(value)} is not a whole number of seconds`);
  }
  return value;
}

const SCALE = { h: 3600, m: 60 } as const;

/** Whole seconds as the API writes a duration: the largest unit that divides it exactly. */
export function duration(value: number, name: string): string {
  const whole = seconds(value, name);
  if (whole <= 0) throw new InvalidArgumentError(`${name} ${whole} is not a positive duration`);
  for (const unit of ["h", "m"] as const) {
    if (whole % SCALE[unit] === 0) return `${whole / SCALE[unit]}${unit}`;
  }
  return `${whole}s`;
}

const DURATION = /^(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?$/;

/** A duration the API sent, `90s` or `1h30m`, in whole seconds. */
export function parseDuration(text: unknown): number {
  const match = typeof text === "string" ? DURATION.exec(text) : null;
  const [h, m, s] = match ? match.slice(1, 4).map((p) => Number(p ?? 0)) : [0, 0, 0];
  const total = h! * 3600 + m! * 60 + s!;
  if (total === 0) throw new TypeError(`invalid duration ${JSON.stringify(text)}`);
  return total;
}

/** `id` as one path segment; empty, `.` and `..` are refused, as URLs drop them. */
export function segment(id: string): string {
  if (typeof id !== "string" || id === "" || id === "." || id === "..") {
    throw new InvalidArgumentError(`${JSON.stringify(id)} is not an id`);
  }
  return encodeURIComponent(id).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`);
}

export function bytes(value: Bytes, name: string): Uint8Array {
  if (typeof value === "string") return new TextEncoder().encode(value);
  if (value instanceof Uint8Array) return value;
  throw new InvalidArgumentError(`${name} is a Uint8Array or a string`);
}

export function toBase64(data: Uint8Array): string {
  let binary = "";
  for (let i = 0; i < data.length; i += 0x8000) {
    binary += String.fromCharCode(...data.subarray(i, i + 0x8000));
  }
  return btoa(binary);
}

const BASE64 = /^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/;

export function fromBase64(text: unknown): Uint8Array {
  if (typeof text !== "string" || !BASE64.test(text)) throw new TypeError("invalid base64");
  const binary = atob(text);
  const out = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) out[i] = binary.charCodeAt(i);
  return out;
}
