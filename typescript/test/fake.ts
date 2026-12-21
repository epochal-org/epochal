// An in-memory API answering through a fake `fetch`, logging every request it saw, and a client on
// it that records each sleep between retries instead of sleeping.
import { Epochal, type ClientOptions, type TimePortal } from "../src/index.js";

export const KEY = "good-key";
export const AS_OF = "2026-03-01T00:00:00Z";

export interface Seen {
  method: string;
  url: URL;
  headers: Headers;
  body: Uint8Array;
  redirect: RequestRedirect | undefined;
  /** The body read as JSON. */
  json(): any;
}

export type Route = (request: Seen) => Response | Promise<Response>;

export function respond(status: number, json?: unknown, headers: Record<string, string> = {}): Response {
  const init = { status, headers: { ...headers } };
  if (json === undefined) return new Response(status === 204 || status === 304 ? null : "", init);
  init.headers["content-type"] = "application/json";
  return new Response(JSON.stringify(json), init);
}

export function error(status: number, kind: string, message: string, extra: Record<string, unknown> = {}): Response {
  return respond(status, { error: { type: kind, message, request_id: "req_9Zp4kL", ...extra } });
}

export class Fake {
  readonly seen: Seen[] = [];
  readonly queue: (Response | Error)[];

  constructor(
    readonly route: Route,
    queue: (Response | Error)[] = [],
  ) {
    this.queue = [...queue];
  }

  get last(): Seen {
    const last = this.seen.at(-1);
    if (!last) throw new Error("no request was sent");
    return last;
  }

  readonly fetch = async (input: RequestInfo | URL, init: RequestInit = {}): Promise<Response> => {
    const body = init.body == null ? new Uint8Array() : new Uint8Array(await new Response(init.body).arrayBuffer());
    const seen: Seen = {
      method: init.method ?? "GET",
      url: new URL(String(input)),
      headers: new Headers(init.headers),
      body,
      redirect: init.redirect,
      json: () => JSON.parse(new TextDecoder().decode(body)),
    };
    this.seen.push(seen);
    if (seen.headers.get("x-api-key") !== KEY) return error(401, "invalid_api_key", "No key matches that token.");
    const next = this.queue.shift();
    if (next instanceof Error) throw next;
    if (next) return next;
    return this.route(seen);
  };
}

/** A client that records each sleep between retries, in milliseconds, and never sleeps. */
export class TestClient extends Epochal {
  readonly slept: number[] = [];

  protected override sleep(ms: number): Promise<void> {
    this.slept.push(ms);
    return Promise.resolve();
  }
}

export function client(fake: Fake, options: ClientOptions = {}): TestClient {
  return new TestClient({ apiKey: KEY, baseUrl: "https://api.test/", fetch: fake.fetch, ...options });
}

export function portal(fake: Fake, asOf: string = AS_OF, options: ClientOptions = {}): TimePortal {
  return client(fake, options).timePortal(asOf);
}
