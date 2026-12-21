// Configuration, errors and retries, the same for every call.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, test } from "node:test";

import {
  APIError,
  Epochal,
  InvalidArgumentError,
  MissingApiKeyError,
  TransportError,
  VERSION,
} from "../src/index.js";
import { AS_OF, client, error, Fake, KEY, respond } from "./fake.js";

const SEARCH = { as_of: AS_OF, request_id: "r", results: [] };
const SANDBOX = {
  id: "sbx_1",
  state: "live",
  as_of: AS_OF,
  network: "none",
  vcpus: 2,
  memory_gib: 4,
  timeout: "1h",
  idle_timeout: "10m",
  created_at: AS_OF,
  metadata: {},
  apps: [],
};

const ok = () => respond(200, SEARCH);
const sandbox = () => respond(200, SANDBOX);

test("a wrong key is refused with the API's error", async () => {
  const fake = new Fake(ok);
  const caught = await client(fake, { apiKey: "bad-key" }).timePortal(AS_OF).search("q").catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.equal(caught.status, 401);
  assert.equal(caught.kind, "invalid_api_key");
  assert.equal(caught.apiMessage, "No key matches that token.");
  assert.equal(caught.requestId, "req_9Zp4kL");
  assert.equal(caught.message, "No key matches that token. (HTTP 401)");
  assert.equal(caught.retryable, false);
});

test("a proxy failure keeps its status and is retried until it passes", async () => {
  const bad = () => new Response("<html>bad gateway</html>", { status: 502 });
  const fake = new Fake(sandbox, [bad(), bad()]);
  const c = client(fake);

  const found = await c.timePortal(AS_OF).getSandbox("sbx_1");

  assert.equal(found.id, "sbx_1");
  assert.equal(fake.seen.length, 3);
  assert.equal(c.slept.length, 2);
});

test("a dropped connection is retried", async () => {
  const fake = new Fake(sandbox, [new TypeError("fetch failed")]);

  await client(fake).timePortal(AS_OF).getSandbox("sbx_1");

  assert.equal(fake.seen.length, 2);
});

for (const [name, failure] of [
  ["500", () => respond(500)],
  ["502", () => respond(502)],
  ["a dropped connection", () => new TypeError("fetch failed")],
] as const) {
  test(`a billed call the server may have done is not repeated: ${name}`, async () => {
    const fake = new Fake(ok, [failure()]);

    await assert.rejects(client(fake).timePortal(AS_OF).search("q"), (e) => e instanceof APIError || e instanceof TransportError);

    assert.equal(fake.seen.length, 1, "search, fetch and page carry no idempotency key");
  });
}

test("retries stop after maxRetries with the last error", async () => {
  const fake = new Fake(() => respond(503));

  const caught = await client(fake, { maxRetries: 2 }).timePortal(AS_OF).search("q").catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.equal(caught.status, 503);
  assert.equal(caught.kind, "unknown");
  assert.ok(caught.retryable);
  assert.equal(fake.seen.length, 3);
});

test("maxRetries 0 sends once", async () => {
  const cause = new TypeError("fetch failed");
  const fake = new Fake(ok, [cause]);

  const caught = await client(fake, { maxRetries: 0 }).timePortal(AS_OF).search("q").catch((e) => e);

  assert.ok(caught instanceof TransportError);
  assert.equal(caught.cause, cause);
  assert.ok(caught.retryable);
  assert.equal(fake.seen.length, 1);
});

function limited(retryAfter: string): Response {
  const response = error(429, "rate_limit_exceeded", "Slow down.");
  response.headers.set("retry-after", retryAfter);
  return response;
}

test("a rate limit waits as long as the API says", async () => {
  const fake = new Fake(ok, [limited("7")]);
  const c = client(fake);

  await c.timePortal(AS_OF).search("q");

  assert.deepEqual(c.slept, [7000]);
});

test("a Retry-After past the budget ends the call with its error", async () => {
  const fake = new Fake(ok, [limited("3600")]);

  const caught = await client(fake).timePortal(AS_OF).search("q").catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.equal(caught.retryAfterMs, 3_600_000);
  assert.equal(fake.seen.length, 1);
});

for (const value of ["inf", "1e20", "172800"]) {
  test(`a Retry-After too long for the budget ends the call: ${value}`, async () => {
    const fake = new Fake(ok, [limited(value)]);
    const c = client(fake);

    await assert.rejects(c.timePortal(AS_OF).search("q"), APIError);

    assert.equal(fake.seen.length, 1);
    assert.deepEqual(c.slept, []);
  });
}

for (const value of ["-1", "nan", "Wed, 21 Oct 2026 07:28:00 GMT", ""]) {
  test(`a Retry-After that is no usable delay falls back to backoff: ${JSON.stringify(value)}`, async () => {
    const fake = new Fake(ok, [limited(value)]);
    const c = client(fake);

    await c.timePortal(AS_OF).search("q");

    assert.equal(c.slept.length, 1);
    assert.ok(c.slept[0]! >= 250 && c.slept[0]! <= 500, String(c.slept[0]));
  });
}

test("backoff grows with each attempt and stays within its ceiling", async () => {
  const fake = new Fake(() => respond(500));
  const c = client(fake);

  await assert.rejects(c.timePortal(AS_OF).getSandbox("sbx_1"), APIError);

  assert.equal(fake.seen.length, 6);
  const ceilings = [500, 1000, 2000, 4000, 8000];
  assert.equal(c.slept.length, ceilings.length);
  c.slept.forEach((ms, i) => assert.ok(ms >= ceilings[i]! / 2 && ms <= ceilings[i]!, `${i}: ${ms}`));
});

/** Answers after `ms`, or fails as fetch does when its signal aborts first. */
function slow(ms: number) {
  return (_: RequestInfo | URL, init: RequestInit = {}) =>
    new Promise<Response>((resolve, reject) => {
      const timer = setTimeout(() => resolve(respond(200, SANDBOX)), ms);
      init.signal?.addEventListener("abort", () => {
        clearTimeout(timer);
        reject(new DOMException("aborted", "AbortError"));
      });
    });
}

test("an attempt that outlasts timeoutMs fails as a retryable transport error", async () => {
  const api = new Epochal({ apiKey: KEY, fetch: slow(1000), timeoutMs: 20, maxRetries: 0 }).timePortal(AS_OF);

  const caught = await api.getSandbox("sbx_1").catch((e) => e);

  assert.ok(caught instanceof TransportError);
  assert.match(caught.message, /timed out after 20 ms/);
  assert.ok(caught.retryable);
});

test("a long poll may outlast a short client timeout", async () => {
  const api = new Epochal({ apiKey: KEY, fetch: slow(60), timeoutMs: 20, maxRetries: 0 }).timePortal(AS_OF);

  await assert.rejects(api.getSandbox("sbx_1"), TransportError);
  const found = await api.getSandbox("sbx_1", { wait: 30 });

  assert.equal(found.id, "sbx_1");
});

test("a refusal is thrown at once", async () => {
  const fake = new Fake(() => error(400, "invalid_request", "Bad query."));

  await assert.rejects(client(fake).timePortal(AS_OF).search("q"), APIError);

  assert.equal(fake.seen.length, 1);
});

describe("against a real HTTP server", () => {
  let close: () => void = () => {};
  afterEach(() => close());

  async function serve(handler: Parameters<typeof createServer>[1]): Promise<string> {
    const server = createServer(handler);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    close = () => server.close();
    return `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
  }

  test("a redirect is never followed, so the key never leaves", async () => {
    const paths: string[] = [];
    const base = await serve((req, res) => {
      paths.push(req.url ?? "");
      if (req.url === "/v1/time-portal/search") {
        res.writeHead(307, { location: "/elsewhere" }).end();
      } else {
        res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(SEARCH));
      }
    });

    const caught = await new Epochal({ apiKey: KEY, baseUrl: base }).timePortal(AS_OF).search("q").catch((e) => e);

    assert.ok(caught instanceof APIError);
    assert.equal(caught.status, 307);
    assert.deepEqual(paths, ["/v1/time-portal/search"]);
  });

  test("each request carries the key, the client's name and a JSON body", async () => {
    let seen: { headers: Record<string, unknown>; body: string } | undefined;
    const base = await serve((req, res) => {
      let body = "";
      req.on("data", (chunk) => (body += chunk));
      req.on("end", () => {
        seen = { headers: req.headers, body };
        res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(SEARCH));
      });
    });

    await new Epochal({ apiKey: KEY, baseUrl: base }).timePortal(AS_OF).search("q");

    assert.equal(seen?.headers["x-api-key"], KEY);
    assert.equal(seen?.headers["user-agent"], `epochal-api-typescript/${VERSION}`);
    assert.equal(seen?.headers["content-type"], "application/json");
    assert.equal(seen?.headers["accept-datetime"], AS_OF);
    assert.deepEqual(JSON.parse(seen?.body ?? ""), { query: "q" });
  });
});

test("a naive instant is refused before any request", () => {
  const fake = new Fake(ok);

  assert.throws(() => client(fake).timePortal("2026-03-01T00:00:00"), InvalidArgumentError);
  assert.throws(() => client(fake).timePortal("yesterday"), InvalidArgumentError);
  assert.throws(() => client(fake).timePortal("2026-02-30"), InvalidArgumentError);
  assert.throws(() => client(fake).timePortal(new Date(NaN)), InvalidArgumentError);
  assert.equal(fake.seen.length, 0);
});

test("the portal holds new work to its instant and reaches a box by id alone", async () => {
  const fake = new Fake(sandbox);
  const api = client(fake).timePortal("2026-03-01");

  await api.createSandbox();
  await api.getSandbox("sbx_1");

  assert.equal(api.asOf.getTime(), Date.UTC(2026, 2, 1, 23, 59, 59));
  assert.equal(fake.seen[0]!.headers.get("accept-datetime"), "2026-03-01T23:59:59Z");
  assert.equal(fake.seen[1]!.headers.get("accept-datetime"), null);
});

test("the portal's instant does not move when the Date it was given does", async () => {
  const fake = new Fake(ok);
  const given = new Date(Date.UTC(2026, 2, 1, 12));
  const api = client(fake).timePortal(given);

  given.setUTCFullYear(2024);
  api.asOf.setUTCFullYear(2023);
  await api.search("q");

  assert.equal(fake.last.headers.get("accept-datetime"), "2026-03-01T12:00:00Z");
});

for (const [asOf, header] of [
  [new Date(Date.UTC(2026, 2, 1, 0, 30, 15, 999)), "2026-03-01T00:30:15Z"],
  ["2026-03-01T09:30:15.999999+09:00", "2026-03-01T00:30:15Z"],
  ["2026-03-01", "2026-03-01T23:59:59Z"],
  ["2026-03-01T12:00:00+02:00", "2026-03-01T10:00:00Z"],
  ["2026-03-01T12:00-0530", "2026-03-01T17:30:00Z"],
] as const) {
  test(`the instant goes out as UTC in whole seconds: ${String(asOf)}`, async () => {
    const fake = new Fake(ok);

    await client(fake).timePortal(asOf).search("q");

    assert.equal(fake.last.headers.get("accept-datetime"), header);
  });
}

describe("the key and URL come from the environment unless given", () => {
  const saved = { key: process.env.EPOCHAL_API_KEY, url: process.env.EPOCHAL_BASE_URL };
  afterEach(() => {
    for (const [name, value] of [
      ["EPOCHAL_API_KEY", saved.key],
      ["EPOCHAL_BASE_URL", saved.url],
    ] as const) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
  });

  test("reads them", () => {
    delete process.env.EPOCHAL_API_KEY;
    delete process.env.EPOCHAL_BASE_URL;
    assert.throws(() => new Epochal(), MissingApiKeyError);
    process.env.EPOCHAL_API_KEY = "";
    assert.throws(() => new Epochal(), MissingApiKeyError);

    process.env.EPOCHAL_API_KEY = "env-key";
    assert.equal(new Epochal().baseUrl, "https://api.epochal.com");
    process.env.EPOCHAL_BASE_URL = "http://127.0.0.1:8080/";
    assert.equal(new Epochal().baseUrl, "http://127.0.0.1:8080");
    assert.equal(new Epochal({ baseUrl: "https://set.test" }).baseUrl, "https://set.test");
    assert.throws(() => new Epochal({ baseUrl: "api.epochal.com" }), InvalidArgumentError);
    assert.throws(() => new Epochal({ maxRetries: -1 }), InvalidArgumentError);
  });
});

test("VERSION is the package's version", () => {
  const pkg = JSON.parse(readFileSync("package.json", "utf8")) as { version: string };
  assert.equal(VERSION, pkg.version);
});

test("the global fetch is called as a browser's must be, not on the client", async () => {
  const original = globalThis.fetch;
  const seen: unknown[] = [];
  globalThis.fetch = function (this: unknown) {
    // A browser's native fetch throws "Illegal invocation" on any other receiver.
    if (this !== globalThis && this !== undefined) throw new TypeError("Illegal invocation");
    seen.push(this);
    return Promise.resolve(respond(200, SEARCH));
  } as typeof fetch;
  try {
    const found = await new Epochal({ apiKey: KEY, baseUrl: "https://api.test" }).timePortal(AS_OF).search("q");
    assert.equal(found.results.length, 0);
    assert.equal(seen.length, 1);
  } finally {
    globalThis.fetch = original;
  }
});

test("a retry sends the bytes the call was given, though the caller reuses its buffer", async () => {
  const data = new Uint8Array([1, 2, 3]);
  const fake = new Fake((r) => {
    if (fake.seen.length === 1) {
      data.set([9, 9, 9]); // the caller fills its buffer with the next chunk while this one waits
      return respond(503);
    }
    return respond(200, { path: "/a", type: "file", size: 3, mode: 0o644 });
  });
  await client(fake).timePortal(AS_OF).writeFile("sbx_1", "/a", data);
  assert.deepEqual(
    fake.seen.map((r) => [...r.body]),
    [
      [1, 2, 3],
      [1, 2, 3],
    ],
  );
});

test("a retry sends the settings the call was given, though the caller changes them", async () => {
  const env: Record<string, string> = { TOKEN: "first" };
  const fake = new Fake(() => {
    if (fake.seen.length === 1) {
      env.TOKEN = "second";
      return respond(503);
    }
    return sandbox();
  });
  await client(fake).timePortal(AS_OF).createSandbox({ env });
  assert.deepEqual(
    fake.seen.map((r) => r.json().env),
    [{ TOKEN: "first" }, { TOKEN: "first" }],
  );
});
