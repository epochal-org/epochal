// The time portal's search, fetch and page, and its sandbox calls.
import assert from "node:assert/strict";
import { test } from "node:test";

import { APIError, CATEGORIES, DecodeError, InvalidArgumentError, typed } from "../src/index.js";
import { AS_OF, client, error, Fake, respond, type Seen } from "./fake.js";

const SEARCH = {
  as_of: AS_OF,
  request_id: "req_9Zp4kL",
  results: [
    {
      title: "Battery plant start pushed back to late 2027",
      url: "https://news.example.com/energy/battery-plant-delay",
      snippet: "The cell maker said commissioning would slip by three quarters…",
      published_at: "2026-02-11T06:12:00Z",
      domain: "example.com",
      language: "en",
      entity: null,
    },
  ],
  entities: [],
};
const NVIDIA = {
  id: "https://world.epochal.com/organization/nvidia",
  type: "organization",
  schema_version: 1,
  updated_at: "2026-02-28T00:00:00Z",
  properties: { name: "NVIDIA" },
};
const ENTITY_SEARCH = {
  as_of: AS_OF,
  request_id: "req_9Zp4kL",
  results: [
    {
      title: "NVIDIA",
      url: "https://world.epochal.com/organization/nvidia",
      snippet: "NVIDIA designs GPUs.",
      published_at: null,
      domain: "world.epochal.com",
      language: "en",
      entity: NVIDIA,
    },
    {
      title: "NVIDIA earnings beat",
      url: "https://news.example.com/nvidia-earnings",
      snippet: "Revenue rose…",
      published_at: "2026-02-26T21:00:00Z",
      domain: "example.com",
      language: "en",
      entity: null,
    },
  ],
  entities: [],
};
const OLDER_SERVER_SEARCH = {
  as_of: AS_OF,
  request_id: "req_9Zp4kL",
  results: [{ title: "NVIDIA earnings beat", url: "https://news.example.com/nvidia-earnings", snippet: "Revenue rose…" }],
};
const FETCH = {
  as_of: AS_OF,
  request_id: "req_9Zp4kL",
  status: "success",
  id: "6b81feebde1a4821a125fb307894e7ad",
  url: "https://news.example.com/energy/battery-plant-delay",
  final_url: "https://news.example.com/energy/battery-plant-delay/",
  title: "Battery plant start pushed back to late 2027",
  description: "The cell maker said commissioning would slip.",
  author: "Jane Doe",
  published_at: "2026-02-11T06:12:00Z",
  language: "en",
  content: "# Battery plant start pushed back to late 2027\n\nThe cell maker said…",
  truncated: true,
  entity: null,
};
const UNREAD = {
  as_of: AS_OF,
  request_id: "req_9Zp4kL",
  status: "error",
  page_error: { http_status_code: 404, message: "Page not found." },
  url: "https://news.example.com/energy/missing",
  final_url: "https://news.example.com/energy/missing",
  title: "",
  content: "",
  truncated: false,
  entity: null,
};
const PAGE_HTML = '<html><head><title>Battery plant</title></head><body>{"not": "json"}</body></html>';
const SANDBOX = {
  id: "sbx_1",
  state: "creating",
  as_of: AS_OF,
  network: "time-portal",
  time_portal_clock: "advancing",
  vcpus: 2,
  memory_gib: 4,
  timeout: "1h30m",
  idle_timeout: "90s",
  created_at: "2026-12-01T10:00:00Z",
  booted_at: null,
  metadata: { run: "7" },
  apps: [{ name: "claude", version: "2.0.1" }],
};

function pageStatus(code: string, message: string): Record<string, string> {
  return { "x-fetch-status-code": code, "x-fetch-status-message": message };
}

function route(request: Seen): Response {
  const sent = request.json();
  if (request.url.pathname === "/v1/time-portal/search") {
    if (sent.query === "nvidia") return respond(200, ENTITY_SEARCH);
    if (sent.query === "older server") return respond(200, OLDER_SERVER_SEARCH);
    if (sent.query === "garbled") return respond(200, { as_of: AS_OF, request_id: "r", results: "not a list" });
    return respond(200, SEARCH);
  }
  if (request.url.pathname === "/v1/time-portal/fetch") {
    if (sent.format === "page") {
      if (sent.url.endsWith("/missing")) return new Response("", { headers: pageStatus("404", "Page not found.") });
      if (sent.url.endsWith("/never")) {
        return new Response("", { headers: pageStatus("0", "No copy at or before Accept-Datetime.") });
      }
      return new Response(PAGE_HTML, {
        headers: { "content-type": "text/html; charset=utf-8", "memento-datetime": AS_OF, ...pageStatus("200", "OK.") },
      });
    }
    if (sent.url.endsWith("/missing")) return respond(200, UNREAD);
    if (sent.url.includes("x.example")) return error(403, "url_not_allowed", "This URL can't be fetched.");
    return respond(200, FETCH);
  }
  return respond(404);
}

const portal = (fake: Fake) => client(fake).timePortal(AS_OF);

test("search sends the instant and only the fields set", async () => {
  const fake = new Fake(route);
  const found = await portal(fake).search("european battery gigafactory delays", { numResults: 5 });

  const seen = fake.last;
  assert.equal(seen.url.href, "https://api.test/v1/time-portal/search");
  assert.equal(seen.headers.get("x-api-key"), "good-key");
  assert.equal(seen.headers.get("accept-datetime"), AS_OF);
  assert.match(seen.headers.get("user-agent") ?? "", /^epochal-api-typescript\//);
  assert.deepEqual(seen.json(), { query: "european battery gigafactory delays", num_results: 5 });
  const hit = found.results[0]!;
  assert.equal(hit.url, "https://news.example.com/energy/battery-plant-delay");
  assert.equal(hit.publishedAt!.toISOString(), "2026-02-11T06:12:00.000Z");
  assert.equal(hit.entity, null);
  assert.equal(found.requestId, "req_9Zp4kL");
  assert.deepEqual(found.entities, []);
  assert.equal(found.asOf!.toISOString(), "2026-03-01T00:00:00.000Z");
});

test("a day is publishedAfter from its first second but asOf to its last", async () => {
  const fake = new Fake(route);
  await client(fake).timePortal("2026-03-01").search("q", { publishedAfter: "2026-02-01", includeText: true });

  assert.deepEqual(fake.last.json(), { query: "q", published_after: "2026-02-01T00:00:00Z", include_text: true });
  assert.equal(fake.last.headers.get("accept-datetime"), "2026-03-01T23:59:59Z");
});

test("an instant keeps its fraction of a second in the body", async () => {
  const fake = new Fake(route);
  await portal(fake).search("q", { publishedAfter: new Date(Date.UTC(2026, 1, 1, 12, 0, 0, 250)) });

  assert.equal(fake.last.json().published_after, "2026-02-01T12:00:00.250000Z");
});

test("CATEGORIES lists only the names the API takes", () => {
  assert.deepEqual([...CATEGORIES], ["news", "finance", "legal", "publications", "companies", "people", "maps"]);
});

test("categories and extra fields go out as given", async () => {
  const fake = new Fake(route);
  await portal(fake).search("q", { categories: ["news", "patents"], extraBody: { rerank: true } });

  assert.deepEqual(fake.last.json(), { query: "q", categories: ["news", "patents"], rerank: true });
});

test("a search naming an entity returns it on its world page result", async () => {
  const found = await portal(new Fake(route)).search("nvidia");

  const [page, news] = found.results;
  assert.ok(page?.entity);
  assert.equal(page.entity.id, page.url);
  assert.equal(page.entity.type, "organization");
  assert.equal(page.entity.schemaVersion, 1);
  assert.equal(page.entity.updatedAt.toISOString(), "2026-02-28T00:00:00.000Z");
  assert.deepEqual(page.entity.properties, { name: "NVIDIA" });
  const t = typed(page.entity);
  assert.ok(t.known && t.type === "organization");
  assert.equal(t.properties.name, "NVIDIA");
  assert.equal(news?.entity, null);
});

test("a response from an older server reads without entities", async () => {
  const found = await portal(new Fake(route)).search("older server");

  assert.equal(found.results[0]!.entity, null);
  assert.equal(found.results[0]!.publishedAt, null);
  assert.deepEqual(found.entities, []);
});

test("a response not of the documented shape is a DecodeError", async () => {
  await assert.rejects(portal(new Fake(route)).search("garbled"), DecodeError);
});

test("fetch reads the page and its dates", async () => {
  const fake = new Fake(route);
  const url = "https://news.example.com/energy/battery-plant-delay";
  const page = await portal(fake).fetch(url, { maxCharacters: 2000 });

  assert.deepEqual(fake.last.json(), { url, max_characters: 2000 });
  assert.equal(fake.last.headers.get("accept-datetime"), AS_OF);
  assert.equal(page.finalUrl, `${url}/`);
  assert.equal(page.status, "success");
  assert.equal(page.pageError, null);
  assert.ok(page.truncated);
  assert.ok(page.content.startsWith("# Battery plant"));
});

test("a page that could not be read is an answer with the site's status", async () => {
  const page = await portal(new Fake(route)).fetch("https://news.example.com/energy/missing");

  assert.equal(page.status, "error");
  assert.deepEqual(page.pageError, { message: "Page not found.", httpStatusCode: 404 });
  assert.equal(page.content, "");
});

test("a URL never fetched is an API error, not retried", async () => {
  const fake = new Fake(route);
  const caught = await portal(fake).fetch("https://x.example/home").catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.deepEqual([caught.status, caught.kind, caught.requestId], [403, "url_not_allowed", "req_9Zp4kL"]);
  assert.equal(caught.retryable, false);
  assert.equal(fake.seen.length, 1);
});

test("page returns the document itself", async () => {
  const fake = new Fake(route);
  const url = "https://news.example.com/energy/battery-plant-delay";
  const doc = await portal(fake).page(url);

  assert.deepEqual(fake.last.json(), { url, format: "page" });
  assert.equal(new TextDecoder().decode(doc.body), PAGE_HTML);
  assert.equal(doc.contentType, "text/html; charset=utf-8");
  assert.equal(doc.mementoDatetime, AS_OF);
  assert.equal(doc.status, "success");
  assert.equal(doc.pageError, null);
});

test("a page that could not be read, or was never archived, is a document with the reason", async () => {
  const api = portal(new Fake(route));

  const missing = await api.page("https://news.example.com/missing");
  const never = await api.page("https://news.example.com/never");

  assert.equal(missing.status, "error");
  assert.deepEqual(missing.pageError, { message: "Page not found.", httpStatusCode: 404 });
  assert.equal(missing.body.length, 0);
  assert.deepEqual(never.pageError, { message: "No copy at or before Accept-Datetime.", httpStatusCode: null });
});

test("createSandbox sends its settings, held to the instant, with one key for all its retries", async () => {
  const fake = new Fake(() => respond(200, SANDBOX), [respond(503)]);
  const box = await portal(fake).createSandbox({
    network: "time-portal",
    timePortalClock: "advancing",
    vcpus: 2,
    memoryGib: 4,
    timeout: 5400,
    idleTimeout: 90,
    env: { TOKEN: "x" },
    metadata: { run: "7" },
    apps: ["claude"],
  });

  const [first, second] = fake.seen;
  assert.equal(second!.url.pathname, "/v1/time-portal/sandbox");
  assert.equal(second!.headers.get("accept-datetime"), AS_OF);
  assert.match(second!.headers.get("idempotency-key") ?? "", /^[0-9a-f]{32}$/);
  assert.equal(first!.headers.get("idempotency-key"), second!.headers.get("idempotency-key"));
  assert.deepEqual(second!.json(), {
    network: "time-portal",
    time_portal_clock: "advancing",
    vcpus: 2,
    memory_gib: 4,
    timeout: "90m",
    idle_timeout: "90s",
    env: { TOKEN: "x" },
    metadata: { run: "7" },
    apps: ["claude"],
  });
  assert.equal(box.state, "creating");
  assert.equal(box.timeout, 5400);
  assert.equal(box.idleTimeout, 90);
  assert.equal(box.timePortalClock, "advancing");
  assert.equal(box.bootedAt, null);
  assert.deepEqual(box.apps, [{ name: "claude", version: "2.0.1" }]);
  assert.deepEqual(box.metadata, { run: "7" });
});

test("each create gets its own key unless given one", async () => {
  const fake = new Fake(() => respond(200, SANDBOX));
  const api = portal(fake);

  await api.createSandbox();
  await api.createSandbox();
  await api.createSandbox({ idempotencyKey: "mine" });

  const keys = fake.seen.map((r) => r.headers.get("idempotency-key"));
  assert.notEqual(keys[0], keys[1]);
  assert.equal(keys[2], "mine");
  assert.deepEqual(fake.seen[0]!.json(), {});
});

test("a setting the API can't take is refused before any request", async () => {
  const fake = new Fake(() => respond(200, SANDBOX));
  const api = portal(fake);

  await assert.rejects(api.createSandbox({ network: "internet" as never }), InvalidArgumentError);
  await assert.rejects(api.createSandbox({ timeout: 0 }), InvalidArgumentError);
  await assert.rejects(api.createSandbox({ idleTimeout: 1.5 }), InvalidArgumentError);
  await assert.rejects(api.listSandboxes({ state: "sleeping" as never }), InvalidArgumentError);
  await assert.rejects(api.getSandbox(".."), InvalidArgumentError);
  assert.equal(fake.seen.length, 0);
});

test("getSandbox waits as long as asked, and an id is one path segment", async () => {
  const fake = new Fake(() => respond(200, SANDBOX));
  await portal(fake).getSandbox("a/b c!", { wait: 30 });

  assert.equal(fake.last.method, "GET");
  assert.equal(fake.last.url.pathname, "/v1/time-portal/sandbox/a%2Fb%20c%21");
  assert.equal(fake.last.url.searchParams.get("wait"), "30s");
  assert.equal(fake.last.headers.get("accept-datetime"), null);
});

test("listSandboxes pages through the account's boxes", async () => {
  const fake = new Fake(() => respond(200, { sandboxes: [SANDBOX], next_cursor: "c2" }));
  const page = await portal(fake).listSandboxes({ state: "live", cursor: "c1", limit: 10 });

  assert.deepEqual([...fake.last.url.searchParams], [
    ["state", "live"],
    ["cursor", "c1"],
    ["limit", "10"],
  ]);
  assert.equal(page.sandboxes[0]!.id, "sbx_1");
  assert.equal(page.nextCursor, "c2");
});

test("a retried terminate that finds the box gone found its own earlier work", async () => {
  const fake = new Fake(() => error(404, "not_found", "No such sandbox."), [respond(502)]);

  await portal(fake).terminateSandbox("sbx_1");

  assert.deepEqual(
    fake.seen.map((r) => [r.method, r.url.pathname]),
    [
      ["DELETE", "/v1/time-portal/sandbox/sbx_1"],
      ["DELETE", "/v1/time-portal/sandbox/sbx_1"],
    ],
  );
});

test("a terminate of a box that never was is a 404 on the first try", async () => {
  const fake = new Fake(() => error(404, "not_found", "No such sandbox."));

  const caught = await portal(fake).terminateSandbox("sbx_1").catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.equal(caught.status, 404);
});

test("startExec runs argv without a shell, with stdin in base64", async () => {
  const fake = new Fake(() => respond(200, { id: "ex_1" }));
  const id = await portal(fake).startExec("sbx_1", ["python3", "-c", "print(input())"], {
    env: { A: "1" },
    cwd: "/work",
    timeout: 120,
    stdin: "héllo\n",
    stdinOpen: true,
  });

  assert.equal(id, "ex_1");
  assert.equal(fake.last.url.pathname, "/v1/time-portal/sandbox/sbx_1/execs");
  assert.match(fake.last.headers.get("idempotency-key") ?? "", /^[0-9a-f]{32}$/);
  assert.deepEqual(fake.last.json(), {
    argv: ["python3", "-c", "print(input())"],
    env: { A: "1" },
    cwd: "/work",
    timeout: "2m",
    stdin_b64: Buffer.from("héllo\n").toString("base64"),
    stdin_open: true,
  });
});

test("argv that is no list of strings naming a program is refused", async () => {
  const fake = new Fake(() => respond(200, { id: "ex_1" }));
  const api = portal(fake);

  for (const argv of ["ls -l", [], [""], ["ls", 1]]) {
    await assert.rejects(api.startExec("sbx_1", argv as never), InvalidArgumentError);
  }
  assert.equal(fake.seen.length, 0);
});

test("readExecOutput reads frames after the offsets and how the command ended", async () => {
  const fake = new Fake(() =>
    respond(200, {
      frames: [
        { stream: "stdout", offset: 4, data_b64: Buffer.from("out\n").toString("base64") },
        { stream: "stderr", offset: 0, data_b64: "" },
      ],
      exit: { reason: "exited", code: 0 },
    }),
  );
  const output = await portal(fake).readExecOutput("sbx_1", "ex_1", { stdoutOffset: 4, wait: 55, maxBytes: 1024 });

  assert.equal(fake.last.url.pathname, "/v1/time-portal/sandbox/sbx_1/execs/ex_1/output");
  assert.deepEqual(Object.fromEntries(fake.last.url.searchParams), {
    stdout_offset: "4",
    stderr_offset: "0",
    wait: "55s",
    max_bytes: "1024",
  });
  assert.equal(output.frames[0]!.stream, "stdout");
  assert.equal(output.frames[0]!.offset, 4);
  assert.equal(new TextDecoder().decode(output.frames[0]!.data), "out\n");
  assert.equal(output.frames[1]!.data.length, 0);
  assert.deepEqual(output.exit, { reason: "exited", code: 0, signal: null, success: true });
});

test("output that is not base64 is a DecodeError", async () => {
  const fake = new Fake(() => respond(200, { frames: [{ stream: "stdout", offset: 0, data_b64: "not base64!" }] }));

  await assert.rejects(portal(fake).readExecOutput("sbx_1", "ex_1"), DecodeError);
});

test("sendExecInput sends exactly one input and returns the next seq", async () => {
  const fake = new Fake(() => respond(200, { next_seq: 3 }));
  const api = portal(fake);

  assert.equal(await api.sendExecInput("sbx_1", "ex_1", 2, { data: new Uint8Array([0, 255]) }), 3);
  assert.deepEqual(fake.last.json(), { seq: 2, data_b64: "AP8=" });
  await api.sendExecInput("sbx_1", "ex_1", 3, { eof: true });
  assert.deepEqual(fake.last.json(), { seq: 3, eof: true });
  await api.sendExecInput("sbx_1", "ex_1", 4, { signal: 15 });
  assert.deepEqual(fake.last.json(), { seq: 4, signal: 15 });
  await assert.rejects(api.sendExecInput("sbx_1", "ex_1", 5, { eof: true, signal: 9 } as never), InvalidArgumentError);
  await assert.rejects(api.sendExecInput("sbx_1", "ex_1", 5, {} as never), InvalidArgumentError);
  assert.equal(fake.seen.length, 3);
});

test("an input out of order says which seq the command expects", async () => {
  const fake = new Fake(() => error(409, "conflict", "Out of order.", { next_seq: 2 }));

  const caught = await portal(fake).sendExecInput("sbx_1", "ex_1", 5, { eof: true }).catch((e) => e);

  assert.ok(caught instanceof APIError);
  assert.equal(caught.nextSeq, 2);
});

test("readFile asks for a range and reads what the box sent", async () => {
  const content = new TextEncoder().encode("0123456789");
  const fake = new Fake((r) => {
    const [, first, last] = /^bytes=(\d+)-(\d*)$/.exec(r.headers.get("range") ?? "") ?? [];
    const start = Number(first);
    if (start >= content.length) return new Response(null, { status: 416, headers: { "content-range": `bytes */${content.length}` } });
    const end = last ? Math.min(Number(last), content.length - 1) : content.length - 1;
    return new Response(content.slice(start, end + 1), {
      status: 206,
      headers: { "content-range": `bytes ${start}-${end}/${content.length}` },
    });
  });
  const api = portal(fake);

  const middle = await api.readFile("sbx_1", "/work/a.txt", { offset: 2, length: 3 });
  assert.equal(fake.last.url.pathname, "/v1/time-portal/sandbox/sbx_1/files");
  assert.equal(fake.last.url.searchParams.get("path"), "/work/a.txt");
  assert.equal(fake.last.headers.get("range"), "bytes=2-4");
  assert.deepEqual([middle.start, new TextDecoder().decode(middle.data), middle.total], [2, "234", 10]);

  const rest = await api.readFile("sbx_1", "/work/a.txt", { offset: 7 });
  assert.equal(fake.last.headers.get("range"), "bytes=7-");
  assert.deepEqual([rest.start, new TextDecoder().decode(rest.data), rest.total], [7, "789", 10]);

  const past = await api.readFile("sbx_1", "/work/a.txt", { offset: 50 });
  assert.deepEqual([past.start, past.data.length, past.total], [50, 0, 10]);

  await assert.rejects(api.readFile("sbx_1", "/work/a.txt", { offset: -1 }), InvalidArgumentError);
  await assert.rejects(api.readFile("sbx_1", "/work/a.txt", { length: 0 }), InvalidArgumentError);
});

test("a whole-file answer to a range read starts at zero", async () => {
  const fake = new Fake(() => new Response("abc"));

  const whole = await portal(fake).readFile("sbx_1", "/a");

  assert.deepEqual([whole.start, new TextDecoder().decode(whole.data), whole.total], [0, "abc", 3]);
});

test("writeFile puts the bytes at the offset and returns the file after", async () => {
  const fake = new Fake(() =>
    respond(200, { path: "/work/a.bin", type: "file", size: 6, mode: 0o644, mtime: "2026-12-01T10:00:00Z" }),
  );
  const stat = await portal(fake).writeFile("sbx_1", "/work/a.bin", new Uint8Array([1, 2, 3]), { offset: 3 });

  const seen = fake.last;
  assert.equal(seen.method, "PUT");
  assert.deepEqual(Object.fromEntries(seen.url.searchParams), { path: "/work/a.bin", offset: "3" });
  assert.equal(seen.headers.get("content-type"), "application/octet-stream");
  assert.deepEqual([...seen.body], [1, 2, 3]);
  assert.deepEqual(stat, {
    path: "/work/a.bin",
    type: "file",
    size: 6,
    mode: 0o644,
    mtime: new Date(Date.UTC(2026, 11, 1, 10)),
    linkTarget: null,
  });
});

test("statFile, listFiles and removeFile name the path; a kind this version doesn't know is other", async () => {
  const fake = new Fake((r) => {
    if (r.url.pathname.endsWith("/files/list")) {
      return respond(200, {
        entries: [
          { path: "link", type: "symlink", size: 4, mode: 0o777, link_target: "/etc" },
          { path: "pipe", type: "fifo", size: 0, mode: 0o600 },
        ],
        next_cursor: null,
      });
    }
    if (r.url.pathname.endsWith("/files/stat")) return respond(200, { path: "/work", type: "directory", size: 0, mode: 0o755 });
    return respond(204);
  });
  const api = portal(fake);

  const stat = await api.statFile("sbx_1", "/work");
  assert.equal(fake.last.url.searchParams.get("path"), "/work");
  assert.equal(stat.type, "directory");

  const listing = await api.listFiles("sbx_1", "/work", { recursive: true, limit: 2 });
  assert.deepEqual(Object.fromEntries(fake.last.url.searchParams), { path: "/work", recursive: "true", limit: "2" });
  assert.deepEqual(
    listing.entries.map((e) => [e.path, e.type, e.linkTarget]),
    [
      ["link", "symlink", "/etc"],
      ["pipe", "other", null],
    ],
  );
  assert.equal(listing.nextCursor, null);

  await api.removeFile("sbx_1", "/work/tmp", { recursive: true });
  assert.equal(fake.last.method, "DELETE");
  assert.deepEqual(Object.fromEntries(fake.last.url.searchParams), { path: "/work/tmp", recursive: "true" });
  await api.removeFile("sbx_1", "/work/a");
  assert.deepEqual(Object.fromEntries(fake.last.url.searchParams), { path: "/work/a" });
});
