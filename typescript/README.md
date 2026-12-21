# @epochal-org/sdk

TypeScript client for the [Epochal](https://epochal.com) API: web search and web fetch over the
live web, and the Time Portal, which holds web search, web fetch and sandboxes to a past instant,
so nothing published or crawled after it is used.

```sh
npm install @epochal-org/sdk
export EPOCHAL_API_KEY=...
```

Runs on Node.js 18 or later, Deno, Bun, and other runtimes with a global `fetch`; it has no
dependencies. Ships ES modules and CommonJS, with types. Create an API key at
https://console.epochal.com/keys; `EPOCHAL_BASE_URL` overrides the API address (default
`https://api.epochal.com`). API docs: https://docs.epochal.com.

```ts
import { Epochal, typed } from "@epochal-org/sdk";

const client = new Epochal();

// The live web.
const live = client.live();
for (const hit of (await live.search("fed rate decision", { location: "US" })).results) {
  console.log(hit.title, hit.url, hit.publishedAt);
}
const page = await live.fetch("https://example.com/news", { maxAge: 3600 });
console.log(page.title);

// The same calls, held to an instant.
const portal = client.timePortal("2025-03-12");
const found = await portal.search("fed rate decision");
for (const hit of found.results) {
  console.log(hit.title, hit.url);
  if (hit.entity) {
    const entity = typed(hit.entity);
    if (entity.known && entity.type === "organization") console.log(" ", entity.properties.name);
  }
}

const held = await portal.fetch("https://example.com/news");
console.log(held.status === "success" ? held.content : held.pageError);
```

- **Live web:** `client.live()` is a `Live`, whose `search` and `fetch` read the web as it is now.
  `search` also takes `location` (a country code such as `"US"`, or a `{ latitude, longitude,
  country? }` point) and `publishedBefore`; `fetch` takes `maxAge`, how many seconds old a cached
  copy may be (`0` reads the page fresh).
- **Time Portal:** `client.timePortal(asOf)` is a `TimePortal` held to `asOf`. Its `search` and
  `fetch` take the live calls' options, less `location`, `publishedBefore` and `maxAge` (passing
  one is a type error, and rejects with `InvalidArgumentError` from JavaScript), and return the
  same `SearchResponse` and `FetchResponse`, with `asOf` set (it is `null` from the live web).
  Both handles have `asOf` (`null` on `Live`), so code written once takes either. Search, fetch,
  page and `createSandbox` are held to the portal's `asOf`; the other calls name a box by id, and
  it keeps its own instant.
- **Methods** of `Live`: `search` and `fetch`. Of `TimePortal`: `search`, `fetch`, `page` (the
  archived page itself), and the sandbox calls `createSandbox`, `getSandbox`, `listSandboxes`,
  `terminateSandbox`, `startExec`, `readExecOutput`, `sendExecInput`, `statFile`, `listFiles`,
  `readFile`, `writeFile`, `removeFile`. Every method returns a promise; a bad argument rejects
  it, before any request.
- **Pages:** a page that could not be read, by `fetch` live or held or by `page`, is returned with
  `status` `"error"` and the site's reason in `pageError`, not thrown.
- **Entities:** a `search` result that is a `https://world.epochal.com/` page carries its entity in
  `results[i].entity` (`null` on every other result), and `fetch` returns such a page's entity in
  `entity`. `entity.properties` is the JSON as sent; `typed(entity)` gives it the type of its
  layout (organization, person, stock, crypto, weather, place, sports), with `known: true`, or
  `known: false` for a type, or a `schemaVersion` of one, this version doesn't model. Properties
  keep the API's field names, such as `founded_year`, and are typed, not checked. Enums are open:
  a value a newer server adds is the string sent.
- **Instants** are a `Date`, an ISO 8601 string with `Z` or an offset, or a day (`"YYYY-MM-DD"`).
  As an `asOf`, a day means its last second, 23:59:59 UTC, as the API reads it; as
  `publishedAfter` or `publishedBefore`, its first. A string without an offset throws
  `InvalidArgumentError`, before any request. Instants in responses are `Date`s.
- **Durations** (`maxAge`, a box's `timeout` and `idleTimeout`, `wait`) are whole seconds.
  **Bytes** are a `Uint8Array`, or a string sent as UTF-8.
- **Retries:** a dropped connection, a timeout, or a 408, 429, 500, 502, 503, 504 or 520-524 is
  retried up to `maxRetries` times (default 5), with jittered exponential backoff that honors
  `Retry-After`, sleeping at most 60 s in all. Search, fetch and page, live or held, are billed
  and can't be deduplicated, so they are retried only on 408, 429 and 503, when the server did
  nothing. Creates and command starts carry an `Idempotency-Key`, so a retry never makes a second
  sandbox or runs a command twice. Redirects are never followed, so the key goes only to the API.
- **Newer servers:** `categories` takes any name, and `search` and `fetch` take `extraBody` for
  fields this version doesn't model, sent as given, so a new search or fetch option needs no new
  release.
- **Options:** `new Epochal({ apiKey, baseUrl, maxRetries, timeoutMs, fetch })`. `timeoutMs` bounds
  one attempt (default 90 s; a wait or file write is given at least 85 s). Pass `fetch` to send
  through your own (proxies, custom agents).
- **Errors** all derive from `EpochalError`: `APIError` (with `status`, `kind`, `apiMessage`,
  `requestId`, `retryAfterMs`, `nextSeq`), `TransportError`, `DecodeError`, `InvalidArgumentError`
  and `MissingApiKeyError`. Each says whether it is `retryable`.

Your API key authorizes billed calls: keep it on a server, not in code sent to a browser.

```ts
// A sandbox held to an instant: run a command and read its output.
const portal = client.timePortal("2025-03-12");
let box = await portal.createSandbox({ network: "time-portal", timeout: 600 });
while (box.state === "creating") box = await portal.getSandbox(box.id, { wait: 30 });
const exec = await portal.startExec(box.id, ["date", "-u"]);
const output = await portal.readExecOutput(box.id, exec, { wait: 30 });
for (const frame of output.frames) console.log(frame.stream, new TextDecoder().decode(frame.data));
await portal.terminateSandbox(box.id);
```

## Development

```sh
npm ci
npm run build      # dist/esm and dist/cjs, with types
npm test           # type-checks and runs the tests in test/
npm run entities   # after spec/entities.json changes: rewrites src/entities.ts
```
