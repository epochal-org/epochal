import {
  API_KEY_ENV,
  APIError,
  DecodeError,
  EpochalError,
  InvalidArgumentError,
  MissingApiKeyError,
  TransportError,
} from "./errors.js";
import {
  type Category,
  type Document,
  type ExecOutput,
  type FetchResponse,
  type FileList,
  type FileRange,
  type FileStat,
  type Location,
  type Network,
  NETWORKS,
  SANDBOX_STATES,
  type SandboxInfo,
  type SandboxList,
  type SandboxState,
  type SearchResponse,
  TIME_PORTAL_CLOCKS,
  type TimePortalClock,
  document,
  execOutput,
  fetchResponse,
  fileList,
  fileStat,
  held,
  sandboxInfo,
  sandboxList,
  searchResponse,
} from "./types.js";
import { VERSION } from "./version.js";
import {
  type Bytes,
  type Instant,
  bytes,
  duration,
  instant,
  instantHeader,
  instantParam,
  seconds,
  segment,
  toBase64,
} from "./wire.js";

export const DEFAULT_BASE_URL = "https://api.epochal.com";
export const BASE_URL_ENV = "EPOCHAL_BASE_URL";
export const DEFAULT_MAX_RETRIES = 5;
/** The longest the API holds a call that waits, such as `getSandbox` with a `wait`, in seconds. */
export const MAX_WAIT = 55;
/** The longest the API takes to answer any call (a file write's deadline), plus 5 s of grace. */
const LONGEST_ANSWER_MS = 85_000;
/** By default a call gives up after 90 s without a complete response. */
export const DEFAULT_TIMEOUT_MS = 90_000;
const USER_AGENT = `epochal-api-typescript/${VERSION}`;

const FIRST_BACKOFF = 0.5;
const MAX_BACKOFF = 8;
/** The most one call sleeps across its retries, in seconds; a `Retry-After` past it ends the call. */
const RETRY_BUDGET = 60;
/** Statuses that mean the server did no work, the only ones a billed call is retried on. */
const NOT_PROCESSED = new Set([408, 429, 503]);

const TIME_PORTAL = "/v1/time-portal";

/** Options of {@link Epochal}. */
export interface ClientOptions {
  /** Defaults to `EPOCHAL_API_KEY`. */
  apiKey?: string;
  /** Defaults to `EPOCHAL_BASE_URL`, then `https://api.epochal.com`. */
  baseUrl?: string;
  /**
   * How many times a call is retried after a dropped connection, a timeout, or a 408, 429, 500,
   * 502, 503, 504 or 520-524, with jittered exponential backoff that honors `Retry-After`,
   * sleeping at most 60 s in all. Search, fetch and page, live or held, are billed, so they are
   * retried only on 408, 429 and 503. `0` disables retries. Default 5.
   */
  maxRetries?: number;
  /** How long one attempt may take, in milliseconds; default 90 s. A call the API may hold, a wait
   * or a file write, is given at least 85 s. */
  timeoutMs?: number;
  /** The `fetch` to send with, for proxies or custom transports; defaults to the global one. */
  fetch?: typeof fetch;
}

/** One request, built once and sent as many times as it is retried. */
/** @internal */
export interface Call<T> {
  method: "GET" | "POST" | "PUT" | "DELETE";
  path: string;
  parse: (response: Response, body: Uint8Array) => T;
  params?: [string, string][];
  headers?: Record<string, string>;
  json?: unknown;
  content?: Uint8Array;
  /** Statuses besides 2xx that are an answer, not an error. */
  accept?: number[];
  /** The API may hold the response back, a wait up to `MAX_WAIT` and a file write longer, which
   * the timeout must allow. */
  hold?: boolean;
  /** Search and fetch are billed and carry no idempotency key: only retried if not processed. */
  billed?: boolean;
}

function env(name: string): string | undefined {
  const proc = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process;
  return proc?.env?.[name];
}

const IN_BROWSER =
  typeof (globalThis as { window?: unknown }).window !== "undefined" &&
  typeof (globalThis as { document?: unknown }).document !== "undefined";

/**
 * An Epochal API client. Each way the API serves the web is a handle from it: {@link live} for the
 * web as it is now, {@link timePortal} for the web held to a past instant. Each method is one API
 * call, retried when that is safe and the failure may pass on its own.
 *
 * ```ts
 * const client = new Epochal();
 * const found = await client.live().search("fed rate decision");
 * const held = await client.timePortal("2025-03-12").search("fed rate decision");
 * ```
 */
export class Epochal {
  /** Where requests go. */
  readonly baseUrl: string;
  readonly #apiKey: string;
  readonly #maxRetries: number;
  readonly #timeoutMs: number;
  readonly #fetch: typeof fetch;

  constructor(options: ClientOptions = {}) {
    const apiKey = options.apiKey || env(API_KEY_ENV);
    if (!apiKey) throw new MissingApiKeyError();
    const maxRetries = options.maxRetries ?? DEFAULT_MAX_RETRIES;
    if (!Number.isInteger(maxRetries) || maxRetries < 0) {
      throw new InvalidArgumentError("maxRetries must be a whole number >= 0");
    }
    const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
    if (!(timeoutMs > 0)) throw new InvalidArgumentError("timeoutMs must be > 0");
    const baseUrl = options.baseUrl || env(BASE_URL_ENV) || DEFAULT_BASE_URL;
    if (!/^https?:\/\//.test(baseUrl)) {
      throw new InvalidArgumentError(`base URL ${JSON.stringify(baseUrl)} is not http(s)`);
    }
    // Bound: a browser's own fetch throws "Illegal invocation" when called on another receiver.
    const send = options.fetch ?? globalThis.fetch?.bind(globalThis);
    if (typeof send !== "function") throw new InvalidArgumentError("no fetch: pass options.fetch");
    this.#apiKey = apiKey;
    this.baseUrl = baseUrl.replace(/\/+$/, "");
    this.#maxRetries = maxRetries;
    this.#timeoutMs = timeoutMs;
    this.#fetch = send;
  }

  /** The live web: web search and web fetch as the web is now. */
  live(): Live {
    return new Live(this);
  }

  /** The time portal held to `asOf`: web search, web fetch and sandboxes as they stood then. A
   * bare day means its last second, 23:59:59 UTC. */
  timePortal(asOf: Instant): TimePortal {
    return new TimePortal(this, asOf);
  }

  /** Waits `ms` milliseconds before a retry. */
  protected sleep(ms: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  /** @internal */
  async send<T>(call: Call<T>): Promise<T> {
    // Fixed once, so a caller changing its objects or reusing its buffer mid-call can't change what
    // a retry sends.
    const body = call.json !== undefined ? JSON.stringify(call.json) : call.content?.slice();
    let slept = 0;
    for (let attempt = 1; ; attempt++) {
      try {
        return await this.#attempt(call, body, attempt > 1);
      } catch (error) {
        const wait = error instanceof EpochalError ? this.#backoff(call, error, attempt, slept) : null;
        if (wait === null) throw error;
        await this.sleep(wait * 1000);
        slept += wait;
      }
    }
  }

  /** Seconds to sleep before retrying `call` after `error` on `attempt` (from 1), or `null` to
   * throw it. Sandbox calls are safe to repeat: reads change nothing, writes land at an offset,
   * stdin goes by `seq`, and creates and starts carry an idempotency key. A billed call is repeated
   * only when the server says it did nothing. */
  #backoff(call: Call<unknown>, error: EpochalError, attempt: number, slept: number): number | null {
    if (!error.retryable || attempt > this.#maxRetries) return null;
    if (call.billed && !(error instanceof APIError && NOT_PROCESSED.has(error.status))) return null;
    const ceiling = Math.min(FIRST_BACKOFF * 2 ** Math.min(attempt - 1, 16), MAX_BACKOFF);
    let wait = ceiling * (0.5 + Math.random() * 0.5);
    if (error instanceof APIError && error.retryAfterMs !== null) {
      wait = Math.max(wait, error.retryAfterMs / 1000);
    }
    return slept + wait > RETRY_BUDGET ? null : wait;
  }

  async #attempt<T>(call: Call<T>, body: string | Uint8Array | undefined, retried: boolean): Promise<T> {
    const headers: Record<string, string> = { "x-api-key": this.#apiKey };
    if (!IN_BROWSER) headers["user-agent"] = USER_AGENT;
    if (call.json !== undefined) headers["content-type"] = "application/json";
    Object.assign(headers, call.headers);
    const query = call.params?.length ? `?${new URLSearchParams(call.params).toString()}` : "";
    const url = `${this.baseUrl}${call.path}${query}`;
    const timeoutMs = call.hold ? Math.max(this.#timeoutMs, LONGEST_ANSWER_MS) : this.#timeoutMs;

    const controller = new AbortController();
    let timedOut = false;
    const timer = setTimeout(() => {
      timedOut = true;
      controller.abort();
    }, timeoutMs);
    let response: Response;
    let read: Uint8Array;
    try {
      response = await this.#fetch(url, {
        method: call.method,
        headers,
        body: body as BodyInit | undefined,
        redirect: "manual",
        signal: controller.signal,
      });
      read = new Uint8Array(await response.arrayBuffer());
    } catch (error) {
      const why = timedOut ? `timed out after ${timeoutMs} ms` : String(error);
      throw new TransportError(`${call.method} ${call.path} failed: ${why}`, { cause: error });
    } finally {
      clearTimeout(timer);
    }

    if (retried && call.method === "DELETE" && response.status === 404) {
      // A retried delete that finds its target gone found the earlier attempt's work.
      return call.parse(response, read);
    }
    const ok = (response.status >= 200 && response.status < 300) || call.accept?.includes(response.status);
    if (!ok) {
      const text = new TextDecoder().decode(read);
      throw APIError.fromResponse(response.status, response.statusText, response.headers, text);
    }
    try {
      return call.parse(response, read);
    } catch (error) {
      throw new DecodeError(`unreadable response to ${call.method} ${call.path}: ${String(error)}`, {
        cause: error,
      });
    }
  }
}

function json<T>(decode: (value: unknown) => T): (response: Response, body: Uint8Array) => T {
  return (_, body) => decode(JSON.parse(new TextDecoder().decode(body)));
}

function none(): void {}

function compact(fields: Record<string, unknown>): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(fields)) {
    if (value === undefined || value === null) continue;
    if (Array.isArray(value) && value.length === 0) continue;
    if (typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === 0) continue;
    out[key] = value;
  }
  return out;
}

function params(fields: Record<string, string | number | boolean | undefined | null>): [string, string][] {
  return Object.entries(fields)
    .filter(([, v]) => v !== undefined && v !== null)
    .map(([k, v]) => [k, String(v)]);
}

function box(sandboxId: string, rest = ""): string {
  return `/sandbox/${segment(sandboxId)}${rest}`;
}

function execution(sandboxId: string, execId: string, rest: string): string {
  return box(sandboxId, `/execs/${segment(execId)}${rest}`);
}

function known<T extends string>(value: T, allowed: readonly T[], what: string): T {
  if (!allowed.includes(value)) throw new InvalidArgumentError(`${JSON.stringify(value)} is not a ${what}`);
  return value;
}

function randomKey(): string {
  const data = new Uint8Array(16);
  const crypto = (globalThis as { crypto?: { getRandomValues?: (a: Uint8Array) => Uint8Array } }).crypto;
  if (crypto?.getRandomValues) crypto.getRandomValues(data);
  else for (let i = 0; i < data.length; i++) data[i] = Math.floor(Math.random() * 256);
  return Array.from(data, (b) => b.toString(16).padStart(2, "0")).join("");
}

/** Every create and start carries a key, so the client's own retries never repeat one. A random
 * one, so it says nothing about when it was made. */
function idempotent(key: string | undefined): Record<string, string> {
  return { "idempotency-key": key ?? randomKey() };
}

function list<T>(value: readonly T[] | undefined, name: string): T[] {
  if (value === undefined) return [];
  if (typeof value === "string" || !Array.isArray(value)) {
    throw new InvalidArgumentError(`${name} is a list of strings, not a string: [${JSON.stringify(value)}]`);
  }
  return [...value];
}

function optional<T, U>(value: T | undefined | null, f: (v: T) => U): U | undefined {
  return value === undefined || value === null ? undefined : f(value);
}

/** Options a search takes, live or held to an instant. */
export interface SearchOptions {
  /** 1 to 20; the server defaults to 10. */
  numResults?: number;
  /** Only pages from these sites, subdomains included. */
  domains?: readonly string[];
  /** Never pages from these sites, subdomains included. */
  excludeDomains?: readonly string[];
  /** Preferred result languages as BCP 47 tags, most preferred first. */
  languages?: readonly string[];
  /** Only pages published at or after this instant; a bare day is its first second, so the day is
   * included. */
  publishedAfter?: Instant;
  /** Only pages in these categories; empty searches everything. A name this version doesn't list
   * is sent as given. */
  categories?: readonly Category[];
  /** Also return each page's full text. */
  includeText?: boolean;
  /** Fields this version doesn't model, sent in the body as given. */
  extraBody?: Record<string, unknown>;
}

/** Options only a live search takes; the time portal's instant already bounds what it returns. */
export interface LiveSearchOptions extends SearchOptions {
  /** Where your user is, so results are localized: a two-letter country code such as `"US"`, or a
   * {@link Location} point. */
  location?: string | Location;
  /** Only pages published before this instant; a bare day is its first second, so the day itself
   * is left out. */
  publishedBefore?: Instant;
}

/** Options a fetch takes, live or held to an instant. */
export interface FetchOptions {
  /** Cut `content` to this many characters; the server defaults to 100,000. */
  maxCharacters?: number;
  /** Fields this version doesn't model, sent in the body as given. */
  extraBody?: Record<string, unknown>;
}

/** Options only a live fetch takes. */
export interface LiveFetchOptions extends FetchOptions {
  /** Serve a cached copy only if it is at most this many seconds old; `0` reads the page fresh. By
   * default any cached copy may be served. */
  maxAge?: number;
}

function searchBody(query: string, options: LiveSearchOptions): Record<string, unknown> {
  const location = options.location;
  return {
    ...compact({
      query,
      num_results: options.numResults,
      domains: list(options.domains, "domains"),
      exclude_domains: list(options.excludeDomains, "excludeDomains"),
      languages: list(options.languages, "languages"),
      location:
        location === undefined || typeof location === "string"
          ? location
          : compact({ latitude: location.latitude, longitude: location.longitude, country: location.country }),
      published_after: optional(options.publishedAfter, instantParam),
      published_before: optional(options.publishedBefore, instantParam),
      categories: list(options.categories, "categories").map(String),
      include_text: options.includeText || undefined,
    }),
    ...options.extraBody,
  };
}

function fetchBody(url: string, options: FetchOptions): Record<string, unknown> {
  return { ...compact({ url, max_characters: options.maxCharacters }), ...options.extraBody };
}

function rejectLiveOnly(options: object, names: string[]): void {
  for (const name of names) {
    if (name in options) {
      throw new InvalidArgumentError(`${name} is a live-only option; the time portal's instant already bounds it`);
    }
  }
}

/**
 * The live web, from {@link Epochal.live}: search and fetch read the web as it is now, and return
 * the types the time portal's do, with `asOf` `null`.
 */
export class Live {
  readonly client: Epochal;

  constructor(client: Epochal) {
    this.client = client;
  }

  /** `null`: the live web is held to no instant, unlike {@link TimePortal.asOf}. */
  get asOf(): null {
    return null;
  }

  /** Web search over the live web. {@link TimePortal.search} takes the same options but
   * `location` and `publishedBefore`. */
  async search(query: string, options: LiveSearchOptions = {}): Promise<SearchResponse> {
    const body = searchBody(query, options);
    return this.client.send({ method: "POST", path: "/v1/search", parse: json(searchResponse), json: body, billed: true });
  }

  /** One page of the live web, as markdown with its metadata. A page that could not be read is
   * returned, with `status` `error`, not thrown. {@link TimePortal.fetch} takes the same options
   * but `maxAge`. */
  async fetch(url: string, options: LiveFetchOptions = {}): Promise<FetchResponse> {
    const body = fetchBody(url, options);
    const headers: Record<string, string> = {};
    if (options.maxAge !== undefined) {
      const age = seconds(options.maxAge, "maxAge");
      if (age < 0) throw new InvalidArgumentError(`maxAge ${age} is negative`);
      headers["cache-control"] = `max-age=${age}`;
    }
    return this.client.send({
      method: "POST",
      path: "/v1/fetch",
      parse: json(fetchResponse),
      headers,
      json: body,
      billed: true,
    });
  }
}

/** Options of {@link TimePortal.createSandbox}. Durations are whole seconds. */
export interface CreateSandboxOptions {
  /** What the box may reach; `none` by default. */
  network?: Network;
  /** The clock the time portal reads the box's web pages and package mirrors at; only with the
   * `time-portal` network, and `fixed` when unset. */
  timePortalClock?: TimePortalClock;
  /** 1 by default. */
  vcpus?: number;
  /** 2 by default. */
  memoryGib?: number;
  /** The box ends this many seconds after it boots; 1 h by default. */
  timeout?: number;
  /** The box ends after this many seconds with no command running; 10 min by default. */
  idleTimeout?: number;
  /** In the environment of every command in the box. Values are not logged. */
  env?: Record<string, string>;
  /** Labels kept with the box and returned with it. */
  metadata?: Record<string, string>;
  /** Apps mounted read-only at `/opt/epochal/bin`, by name. An app is a current build, not one as
   * of `asOf`, so a box that uses one is not strictly held to `asOf`. */
  apps?: readonly string[];
  /** A create repeated with the same key makes one box. Defaults to a fresh key, which covers this
   * call's own retries. */
  idempotencyKey?: string;
}

/** Options of {@link TimePortal.startExec}. */
export interface StartExecOptions {
  env?: Record<string, string>;
  /** The working directory; the image's `HOME` by default. */
  cwd?: string;
  /** Kills the command after this many seconds; 1 h by default. */
  timeout?: number;
  /** Bytes written to stdin at start, at most 1 MiB. */
  stdin?: Bytes;
  /** Keeps stdin open for {@link TimePortal.sendExecInput}; otherwise it is closed after `stdin`. */
  stdinOpen?: boolean;
  /** A start repeated with the same key runs the command once. */
  idempotencyKey?: string;
}

/** One input of {@link TimePortal.sendExecInput}: exactly one of `data`, `eof` or `signal`. */
export type ExecInput = { data: Bytes } | { eof: true } | { signal: number };

/**
 * The time portal held to one instant, from {@link Epochal.timePortal}: search, fetch, page and new
 * boxes are held to {@link asOf}. Calls on an existing box take its id, and the box keeps the
 * instant it was made with.
 */
export class TimePortal {
  readonly client: Epochal;
  /** The instant search, fetch and new boxes are held to. */
  readonly asOf: Date;
  readonly #header: string;

  constructor(client: Epochal, asOf: Instant) {
    this.client = client;
    this.asOf = instant(asOf, true);
    this.#header = instantHeader(asOf);
  }

  #send<T>(call: Call<T>): Promise<T> {
    return this.client.send({ ...call, path: `${TIME_PORTAL}${call.path}` });
  }

  get #held(): Record<string, string> {
    return { "accept-datetime": this.#header };
  }

  /** Web search as it would have answered at {@link asOf}. Takes the options of
   * {@link Live.search} but the live-only `location` and `publishedBefore`. */
  async search(query: string, options: SearchOptions = {}): Promise<SearchResponse> {
    rejectLiveOnly(options, ["location", "publishedBefore"]);
    const body = searchBody(query, options);
    return this.#send({
      method: "POST",
      path: "/search",
      parse: json(held(searchResponse)),
      headers: this.#held,
      json: body,
      billed: true,
    });
  }

  /** One page as it read at {@link asOf}, as markdown with its metadata. A page that could not be
   * read is returned, with `status` `error`, not thrown. Takes the options of {@link Live.fetch}
   * but the live-only `maxAge`. */
  async fetch(url: string, options: FetchOptions = {}): Promise<FetchResponse> {
    rejectLiveOnly(options, ["maxAge"]);
    const body = fetchBody(url, options);
    return this.#send({
      method: "POST",
      path: "/fetch",
      parse: json(held(fetchResponse)),
      headers: this.#held,
      json: body,
      billed: true,
    });
  }

  /** The archived page itself (HTML, PDF, ...) as it stood at {@link asOf}, with its type. A page
   * that could not be read is returned, with `status` `error`, not thrown. */
  async page(url: string): Promise<Document> {
    return this.#send({
      method: "POST",
      path: "/fetch",
      parse: (response, body) => document(body, response.headers),
      headers: this.#held,
      json: { url, format: "page" },
      billed: true,
    });
  }

  /** Creates a box held to {@link asOf}; it is usually still `creating`. Anything not set takes
   * the API's default: no network, 1 vCPU, 2 GiB, a 1 h lifetime and a 10 min idle timeout. The
   * box boots the newest Ubuntu build dated on or before {@link asOf}. */
  async createSandbox(options: CreateSandboxOptions = {}): Promise<SandboxInfo> {
    const body = compact({
      network: optional(options.network, (n) => known(n, NETWORKS, "Network")),
      time_portal_clock: optional(options.timePortalClock, (c) => known(c, TIME_PORTAL_CLOCKS, "TimePortalClock")),
      vcpus: options.vcpus,
      memory_gib: options.memoryGib,
      timeout: optional(options.timeout, (t) => duration(t, "timeout")),
      idle_timeout: optional(options.idleTimeout, (t) => duration(t, "idleTimeout")),
      env: options.env,
      metadata: options.metadata,
      apps: list(options.apps, "apps"),
    });
    return this.#send({
      method: "POST",
      path: "/sandbox",
      parse: json(sandboxInfo),
      headers: { ...this.#held, ...idempotent(options.idempotencyKey) },
      json: body,
    });
  }

  /** A box as it is now, or, with `wait` (seconds), once it leaves `creating` or `wait` passes,
   * whichever is first; the API holds a wait for at most {@link MAX_WAIT} seconds. */
  async getSandbox(sandboxId: string, options: { wait?: number } = {}): Promise<SandboxInfo> {
    const wait = optional(options.wait, (w) => duration(w, "wait"));
    return this.#send({
      method: "GET",
      path: box(sandboxId),
      parse: json(sandboxInfo),
      params: params({ wait }),
      hold: wait !== undefined,
    });
  }

  /** One page of the account's boxes; `limit` is 1 to 100. */
  async listSandboxes(options: { state?: SandboxState; cursor?: string; limit?: number } = {}): Promise<SandboxList> {
    return this.#send({
      method: "GET",
      path: "/sandbox",
      parse: json(sandboxList),
      params: params({
        state: optional(options.state, (s) => known(s, SANDBOX_STATES, "SandboxState")),
        cursor: options.cursor,
        limit: options.limit,
      }),
    });
  }

  /** Ends a box now. Terminating an ended box succeeds. */
  async terminateSandbox(sandboxId: string): Promise<void> {
    return this.#send({ method: "DELETE", path: box(sandboxId), parse: none });
  }

  /** Starts `argv`, run without a shell, and returns the command's id. */
  async startExec(sandboxId: string, argv: readonly string[], options: StartExecOptions = {}): Promise<string> {
    if (
      !Array.isArray(argv) ||
      argv.length === 0 ||
      !argv[0] ||
      !argv.every((a: unknown) => typeof a === "string")
    ) {
      throw new InvalidArgumentError("argv is a non-empty list of strings naming a program, run without a shell");
    }
    const stdin = optional(options.stdin, (s) => bytes(s, "stdin"));
    const body = compact({
      argv: [...argv],
      env: options.env,
      cwd: options.cwd,
      timeout: optional(options.timeout, (t) => duration(t, "timeout")),
      stdin_b64: stdin?.length ? toBase64(stdin) : undefined,
      stdin_open: options.stdinOpen || undefined,
    });
    return this.#send({
      method: "POST",
      path: box(sandboxId, "/execs"),
      parse: json((j) => {
        const id = (j as { id?: unknown }).id;
        if (id === undefined || id === null) throw new TypeError("no id");
        return String(id);
      }),
      headers: idempotent(options.idempotencyKey),
      json: body,
    });
  }

  /** A command's output after the offsets; with `wait` (seconds), held until there is new output,
   * the command ends, or `wait` passes (at most {@link MAX_WAIT}). */
  async readExecOutput(
    sandboxId: string,
    execId: string,
    options: { stdoutOffset?: number; stderrOffset?: number; wait?: number; maxBytes?: number } = {},
  ): Promise<ExecOutput> {
    const wait = optional(options.wait, (w) => duration(w, "wait"));
    return this.#send({
      method: "GET",
      path: execution(sandboxId, execId, "/output"),
      parse: json(execOutput),
      params: params({
        stdout_offset: options.stdoutOffset ?? 0,
        stderr_offset: options.stderrOffset ?? 0,
        wait,
        max_bytes: options.maxBytes,
      }),
      hold: wait !== undefined,
    });
  }

  /** Applies one of `data` (at most 1 MiB), `eof` or `signal` as input number `seq` (from 0) and
   * returns the next `seq`. An input already applied is not applied again; one out of order throws
   * an {@link APIError} with the `nextSeq` the command expects. */
  async sendExecInput(sandboxId: string, execId: string, seq: number, input: ExecInput): Promise<number> {
    const given = input as { data?: Bytes; eof?: boolean; signal?: number };
    const count = Number(given.data !== undefined) + Number(given.eof === true) + Number(given.signal !== undefined);
    if (count !== 1) throw new InvalidArgumentError("send exactly one of data, eof or signal");
    const body = compact({
      seq,
      data_b64: optional(given.data, (d) => toBase64(bytes(d, "data"))),
      eof: given.eof || undefined,
      signal: given.signal,
    });
    return this.#send({
      method: "POST",
      path: execution(sandboxId, execId, "/input"),
      parse: json((j) => {
        const next = (j as { next_seq?: unknown }).next_seq;
        if (!Number.isInteger(next)) throw new TypeError("no next_seq");
        return next as number;
      }),
      json: body,
    });
  }

  /** Metadata of `path`, without following a final symlink. */
  async statFile(sandboxId: string, path: string): Promise<FileStat> {
    return this.#send({ method: "GET", path: box(sandboxId, "/files/stat"), parse: json(fileStat), params: [["path", path]] });
  }

  /** One page of the entries under `path`; `limit` is 1 to 100. */
  async listFiles(
    sandboxId: string,
    path: string,
    options: { recursive?: boolean; cursor?: string; limit?: number } = {},
  ): Promise<FileList> {
    return this.#send({
      method: "GET",
      path: box(sandboxId, "/files/list"),
      parse: json(fileList),
      params: params({
        path,
        recursive: options.recursive ? "true" : undefined,
        cursor: options.cursor,
        limit: options.limit,
      }),
    });
  }

  /** Bytes of `path` from `offset`: `length` of them, or as many as the box sends in one call
   * (16 MiB). A read at or past the end returns no bytes rather than throwing. */
  async readFile(sandboxId: string, path: string, options: { offset?: number; length?: number } = {}): Promise<FileRange> {
    const offset = options.offset ?? 0;
    const length = options.length;
    if (!Number.isInteger(offset) || offset < 0 || (length !== undefined && (!Number.isInteger(length) || length <= 0))) {
      throw new InvalidArgumentError("a read starts at a whole offset >= 0 and asks for at least one byte");
    }
    const last = length === undefined ? "" : String(offset + length - 1);
    return this.#send({
      method: "GET",
      path: box(sandboxId, "/files"),
      params: [["path", path]],
      headers: { range: `bytes=${offset}-${last}` },
      accept: [416],
      parse: (response, body) => {
        const [first, total] = contentRange(response.headers.get("content-range"));
        if (response.status === 416) return { start: offset, data: new Uint8Array(), total };
        if (response.status === 206) return { start: first ?? offset, data: body, total };
        if (response.status === 200) return { start: 0, data: body, total: body.length };
        throw new TypeError(`${path}: a range read answered HTTP ${response.status}`);
      },
    });
  }

  /** Writes `data` (at most 8 MiB) into `path` at `offset` and returns the file after. Offset 0
   * replaces the file; a later offset writes into it, zero-filling any gap. */
  async writeFile(sandboxId: string, path: string, data: Bytes, options: { offset?: number } = {}): Promise<FileStat> {
    return this.#send({
      method: "PUT",
      path: box(sandboxId, "/files"),
      params: [
        ["path", path],
        ["offset", String(options.offset ?? 0)],
      ],
      headers: { "content-type": "application/octet-stream" },
      content: bytes(data, "data"),
      parse: json(fileStat),
      hold: true,
    });
  }

  /** Removes `path`; a directory only with `recursive`. */
  async removeFile(sandboxId: string, path: string, options: { recursive?: boolean } = {}): Promise<void> {
    return this.#send({
      method: "DELETE",
      path: box(sandboxId, "/files"),
      params: params({ path, recursive: options.recursive ? "true" : undefined }),
      parse: none,
    });
  }
}

// `bytes <first>-<last>/<size>` or `bytes */<size>`: the first byte and the size.
function contentRange(value: string | null): [number | null, number | null] {
  const text = (value ?? "").replace(/^bytes /, "");
  const slash = text.lastIndexOf("/");
  const span = slash < 0 ? "" : text.slice(0, slash);
  const size = slash < 0 ? text : text.slice(slash + 1);
  const first = span.split("-")[0] ?? "";
  return [/^\d+$/.test(first) ? Number(first) : null, /^\d+$/.test(size) ? Number(size) : null];
}
