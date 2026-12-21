// What the API returns, read from its JSON. Fields a newer server adds are ignored, and an enum
// value it adds reads as the string sent, so an older SDK keeps working.
import { ENTITY_LAYOUTS, type TypedEntity } from "./entities.js";
import { fromBase64, parseDuration, parseInstant } from "./wire.js";

/** A string enum a newer server may add values to; those read as the string sent. */
type Open<T extends string> = T | (string & {});

/** Whether a fetched page was read. */
export type PageStatus = Open<"success" | "error">;
/** What a sandbox may reach on the network: `none`, or `time-portal`, the web as it stood at the
 * box's clock, through the time portal, and package mirrors held to it (each page read is billed). */
export type Network = "none" | "time-portal";
/** The clock the time portal reads a sandbox's web pages and package mirrors at: `fixed` at the
 * box's `asOf` (the default), or `advancing` from it with the time elapsed in the box. */
export type TimePortalClock = "fixed" | "advancing";
/** Where a sandbox is in its life. `ended`: terminated, timed out or idle, its files and output
 * gone. `failed`: never booted; `error` says why. */
export type SandboxState = "creating" | "live" | "ended" | "failed";
/** Which stream a piece of output came from. */
export type Stream = Open<"stdout" | "stderr">;
/** What kind of file a path is; `other` is anything else, including kinds a newer server names. */
export type FileType = "file" | "directory" | "symlink" | "other";
/** Why a command ended. `lost`: the box stopped reporting on it. */
export type ExitReason = Open<"exited" | "signaled" | "out_of_memory" | "timeout" | "sandbox_ended" | "lost">;
/** A kind of page a search can be narrowed to. `finance`: SEC filings. `legal`: court opinions,
 * statutes, regulations and sanctions. `publications`: academic articles. `companies` and
 * `people`: profiles. `maps`: places. A name not listed here is sent as given. */
export type Category = Open<"news" | "finance" | "legal" | "publications" | "companies" | "people" | "maps">;

/** Every category this version names, in the API's order. */
export const CATEGORIES = ["news", "finance", "legal", "publications", "companies", "people", "maps"] as const;
export const NETWORKS: readonly Network[] = ["none", "time-portal"];
export const TIME_PORTAL_CLOCKS: readonly TimePortalClock[] = ["fixed", "advancing"];
export const SANDBOX_STATES: readonly SandboxState[] = ["creating", "live", "ended", "failed"];

/** Where the user a live search is for is, as a point, optionally pinned to a country. A bare
 * country is a two-letter ISO 3166-1 code passed as a string, such as `"US"`. */
export interface Location {
  /** Degrees north, -90 to 90. */
  latitude: number;
  /** Degrees east, -180 to 180. */
  longitude: number;
  /** A two-letter ISO 3166-1 code, such as `US`. */
  country?: string;
}

/** A company, person, place, stock, crypto asset, city's weather or sports league. {@link typed}
 * reads `properties` as the layout of its type. */
export interface Entity {
  /** Its stable URL, `https://world.epochal.com/<type>/<key>`. */
  id: string;
  /** Such as `organization`, `person` or `weather`; newer servers may name more. */
  type: string;
  /** The version of `properties`' layout for this `type`. */
  schemaVersion: number;
  updatedAt: Date;
  /** The JSON as sent, laid out as the API reference describes for `type` and `schemaVersion`. */
  properties: Record<string, unknown>;
}

/** One search result. */
export interface SearchResult {
  title: string;
  url: string;
  /** A short passage from the page that matches the query. */
  snippet: string;
  /** The page's extracted text, when `includeText` was set. */
  text: string | null;
  publishedAt: Date | null;
  domain: string | null;
  /** BCP 47 tag, if detected. */
  language: string | null;
  /** The entity this `https://world.epochal.com/` result is the page of, as fetch returns it for
   * `url`; `null` for every other result. */
  entity: Entity | null;
}

/** Web search results, ranked best first, from live search or the time portal. */
export interface SearchResponse {
  /** Identifies the request in Epochal's logs; quote it when reporting a problem. */
  requestId: string;
  results: SearchResult[];
  /** Reserved; entities come on {@link SearchResult.entity}. */
  entities: Entity[];
  /** The instant the time portal held the search to; `null` from live search. */
  asOf: Date | null;
}

/** Why a page could not be read. */
export interface PageError {
  message: string;
  /** The status the site answered with; `null` when no site answered or, in the time portal,
   * nothing is archived at the as-of instant. */
  httpStatusCode: number | null;
}

/** A page as markdown with its metadata, from live fetch or the time portal. A page that could not
 * be read is still a response, and is billed: `status` is `error`, `pageError` says why and
 * `content` is empty. */
export interface FetchResponse {
  requestId: string;
  url: string;
  /** The URL the content was read from, after redirects and normalization. */
  finalUrl: string;
  title: string;
  /** The page's extracted text as markdown. */
  content: string;
  /** Whether `maxCharacters` cut `content` short. */
  truncated: boolean;
  status: PageStatus;
  pageError: PageError | null;
  /** Identifies the exact stored version served, if known. */
  id: string | null;
  description: string | null;
  author: string | null;
  publishedAt: Date | null;
  language: string | null;
  /** The entity this `https://world.epochal.com/` URL is the page of. */
  entity: Entity | null;
  /** The instant the time portal held the read to; `null` from live fetch. */
  asOf: Date | null;
}

/** A page as the archived document itself. A page that could not be read is still a document, and
 * is billed: `status` is `error`, `pageError` says why and `body` is empty. */
export interface Document {
  body: Uint8Array;
  /** Such as `text/html; charset=utf-8`, when the archive knows it. */
  contentType: string | null;
  /** The instant the document was held to, from `Memento-Datetime`, in RFC 3339. */
  mementoDatetime: string | null;
  status: PageStatus;
  pageError: PageError | null;
}

/** Why a sandbox failed or ended. */
export interface SandboxFailure {
  /** A stable machine-readable code, such as `lifetime_expired`, `idle_expired`, `out_of_memory`,
   * `spend_limit_reached` or `credential_revoked`. */
  kind: string;
  message: string;
}

export interface SandboxApp {
  name: string;
  version: string;
}

/** A sandbox as the API describes it. Durations are whole seconds. */
export interface SandboxInfo {
  id: string;
  state: Open<SandboxState>;
  /** The instant its clock and network start at. */
  asOf: Date;
  network: Open<Network>;
  vcpus: number;
  memoryGib: number;
  /** Its lifetime from boot, in seconds. */
  timeout: number;
  /** In seconds. */
  idleTimeout: number;
  createdAt: Date;
  /** When it booted; billing starts here. */
  bootedAt: Date | null;
  expiresAt: Date | null;
  endedAt: Date | null;
  error: SandboxFailure | null;
  metadata: Record<string, string>;
  apps: SandboxApp[];
  /** The clock the time portal reads at, on the `time-portal` network; `null` on any other network
   * and from a server that predates the field. */
  timePortalClock: Open<TimePortalClock> | null;
}

/** A page of sandboxes. */
export interface SandboxList {
  sandboxes: SandboxInfo[];
  /** Where the next page starts; `null` on the last page. */
  nextCursor: string | null;
}

/** How a command ended. */
export interface ExecExit {
  reason: ExitReason;
  /** The exit status, when `reason` is `exited`. */
  code: number | null;
  /** The signal number, when `reason` is `signaled`. */
  signal: number | null;
  /** Whether it exited with status 0. */
  success: boolean;
}

/** A piece of a command's output. */
export interface ExecFrame {
  stream: Stream;
  /** Where `data` starts in its stream. */
  offset: number;
  data: Uint8Array;
}

/** Output after the offsets asked for. A frame may repeat bytes before the offset asked for, and a
 * gap means the box kept no copy of the bytes in it. */
export interface ExecOutput {
  frames: ExecFrame[];
  /** How the command ended, once it has and every frame up to its end was returned. */
  exit: ExecExit | null;
}

/** One path's metadata. */
export interface FileStat {
  /** Its absolute path; in a directory listing, its path relative to the listed directory. */
  path: string;
  type: FileType;
  size: number;
  /** Permission bits, e.g. `0o644`. */
  mode: number;
  /** When it last changed, by the box's clock. */
  mtime: Date | null;
  linkTarget: string | null;
}

/** A page of a directory's entries. */
export interface FileList {
  entries: FileStat[];
  nextCursor: string | null;
}

/** Bytes of a file. */
export interface FileRange {
  /** Where `data` starts in the file. */
  start: number;
  /** Empty when the read starts at or past the end. */
  data: Uint8Array;
  /** The file's whole size, when the box said. */
  total: number | null;
}

/**
 * `entity.properties` as the layout of its type at its `schemaVersion`, such as
 * `OrganizationProperties`, with `known: true`; or `known: false` with the properties as sent, for
 * a type or layout this version doesn't model. The properties are the JSON as sent, typed but not
 * checked: fields a newer server adds stay in them.
 *
 * ```ts
 * const t = typed(entity);
 * if (t.known && t.type === "organization") console.log(t.properties.name);
 * ```
 */
export function typed(entity: Entity): TypedEntity {
  const layout = (ENTITY_LAYOUTS as Record<string, number>)[entity.type];
  return {
    known: layout !== undefined && layout === entity.schemaVersion,
    type: entity.type,
    schemaVersion: entity.schemaVersion,
    properties: entity.properties,
  } as TypedEntity;
}

// Readers: each throws a TypeError on JSON not of the documented shape, which the client reports as
// a DecodeError.

type Json = Record<string, unknown>;

function object(value: unknown, what = "an object"): Json {
  if (value === null || typeof value !== "object" || Array.isArray(value)) {
    throw new TypeError(`expected ${what}, got ${JSON.stringify(value)}`);
  }
  return value as Json;
}

function list(value: unknown, key: string): unknown[] {
  if (!Array.isArray(value)) throw new TypeError(`${key}: expected a list, got ${JSON.stringify(value)}`);
  return value;
}

function str(j: Json, key: string): string {
  const v = j[key];
  if (typeof v !== "string") throw new TypeError(`${key}: expected a string, got ${JSON.stringify(v)}`);
  return v;
}

function optStr(j: Json, key: string): string | null {
  return j[key] == null ? null : str(j, key);
}

function int(j: Json, key: string): number {
  const v = j[key];
  if (!Number.isInteger(v)) throw new TypeError(`${key}: expected an integer, got ${JSON.stringify(v)}`);
  return v as number;
}

function optInt(j: Json, key: string): number | null {
  return j[key] == null ? null : int(j, key);
}

function bool(j: Json, key: string): boolean {
  const v = j[key];
  if (typeof v !== "boolean") throw new TypeError(`${key}: expected a boolean, got ${JSON.stringify(v)}`);
  return v;
}

function optInstant(j: Json, key: string): Date | null {
  return j[key] == null ? null : parseInstant(j[key]);
}

function strings(value: unknown, key: string): Record<string, string> {
  if (value == null) return {};
  const j = object(value, `${key} to be an object`);
  for (const k of Object.keys(j)) str(j, k);
  return j as Record<string, string>;
}

export function entity(value: unknown): Entity {
  const j = object(value);
  return {
    id: str(j, "id"),
    type: str(j, "type"),
    schemaVersion: int(j, "schema_version"),
    updatedAt: parseInstant(j.updated_at),
    properties: j.properties == null ? {} : object(j.properties, "properties to be an object"),
  };
}

function optEntity(value: unknown): Entity | null {
  return value == null ? null : entity(value);
}

function searchResult(value: unknown): SearchResult {
  const j = object(value);
  return {
    title: str(j, "title"),
    url: str(j, "url"),
    snippet: str(j, "snippet"),
    text: optStr(j, "text"),
    publishedAt: optInstant(j, "published_at"),
    domain: optStr(j, "domain"),
    language: optStr(j, "language"),
    entity: optEntity(j.entity),
  };
}

export function searchResponse(value: unknown): SearchResponse {
  const j = object(value);
  return {
    requestId: str(j, "request_id"),
    results: list(j.results, "results").map(searchResult),
    entities: (j.entities == null ? [] : list(j.entities, "entities")).map(entity),
    asOf: optInstant(j, "as_of"),
  };
}

export function fetchResponse(value: unknown): FetchResponse {
  const j = object(value);
  const error = j.page_error == null ? null : object(j.page_error, "page_error to be an object");
  return {
    requestId: str(j, "request_id"),
    url: str(j, "url"),
    finalUrl: str(j, "final_url"),
    title: str(j, "title"),
    content: str(j, "content"),
    truncated: bool(j, "truncated"),
    status: j.status == null ? "success" : str(j, "status"),
    pageError: error && { message: str(error, "message"), httpStatusCode: optInt(error, "http_status_code") },
    id: optStr(j, "id"),
    description: optStr(j, "description"),
    author: optStr(j, "author"),
    publishedAt: optInstant(j, "published_at"),
    language: optStr(j, "language"),
    entity: optEntity(j.entity),
    asOf: optInstant(j, "as_of"),
  };
}

export function document(body: Uint8Array, headers: Headers): Document {
  let status: PageStatus = "success";
  let pageError: PageError | null = null;
  const code = headers.get("x-fetch-status-code");
  if (code !== null) {
    const number = /^\s*[+-]?\d+\s*$/.test(code) ? Number(code) : NaN;
    if (Number.isNaN(number)) {
      status = "unknown";
    } else if (number < 200 || number >= 300) {
      const message = headers.get("x-fetch-status-message") || "The page could not be read.";
      status = "error";
      pageError = { message, httpStatusCode: number || null };
    }
  }
  return {
    body,
    contentType: headers.get("content-type"),
    mementoDatetime: headers.get("memento-datetime"),
    status,
    pageError,
  };
}

export function sandboxInfo(value: unknown): SandboxInfo {
  const j = object(value);
  const error = j.error ? object(j.error, "error to be an object") : null;
  return {
    id: str(j, "id"),
    state: str(j, "state"),
    asOf: parseInstant(j.as_of),
    network: str(j, "network"),
    vcpus: int(j, "vcpus"),
    memoryGib: int(j, "memory_gib"),
    timeout: parseDuration(j.timeout),
    idleTimeout: parseDuration(j.idle_timeout),
    createdAt: parseInstant(j.created_at),
    bootedAt: optInstant(j, "booted_at"),
    expiresAt: optInstant(j, "expires_at"),
    endedAt: optInstant(j, "ended_at"),
    error: error && { kind: str(error, "type"), message: str(error, "message") },
    metadata: strings(j.metadata, "metadata"),
    apps: (j.apps == null ? [] : list(j.apps, "apps")).map((a) => {
      const app = object(a);
      return { name: str(app, "name"), version: str(app, "version") };
    }),
    timePortalClock: j.time_portal_clock ? str(j, "time_portal_clock") : null,
  };
}

export function sandboxList(value: unknown): SandboxList {
  const j = object(value);
  return { sandboxes: list(j.sandboxes, "sandboxes").map(sandboxInfo), nextCursor: optStr(j, "next_cursor") };
}

export function execOutput(value: unknown): ExecOutput {
  const j = object(value);
  const frames = list(j.frames, "frames").map((f) => {
    const frame = object(f);
    return { stream: str(frame, "stream"), offset: int(frame, "offset"), data: fromBase64(frame.data_b64) };
  });
  let exit: ExecExit | null = null;
  if (j.exit) {
    const e = object(j.exit);
    const reason = str(e, "reason");
    const code = optInt(e, "code");
    exit = { reason, code, signal: optInt(e, "signal"), success: reason === "exited" && code === 0 };
  }
  return { frames, exit };
}

export function fileStat(value: unknown): FileStat {
  const j = object(value);
  const type = str(j, "type");
  return {
    path: str(j, "path"),
    type: (["file", "directory", "symlink"].includes(type) ? type : "other") as FileType,
    size: int(j, "size"),
    mode: int(j, "mode"),
    mtime: optInstant(j, "mtime"),
    linkTarget: optStr(j, "link_target"),
  };
}

export function fileList(value: unknown): FileList {
  const j = object(value);
  return { entries: list(j.entries, "entries").map(fileStat), nextCursor: optStr(j, "next_cursor") };
}

/** `as_of` of a time portal answer, which must carry the instant it was held to; one without, such
 * as a live answer, is not the portal's. */
export function held<T>(decode: (value: unknown) => T): (value: unknown) => T {
  return (value) => {
    if (object(value).as_of == null) throw new TypeError("a time portal answer without as_of");
    return decode(value);
  };
}
