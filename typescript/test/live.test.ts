// Live search and fetch, and the time portal taking the same calls less the live-only options.
import assert from "node:assert/strict";
import { test } from "node:test";

import { DecodeError, InvalidArgumentError, type Live, type TimePortal } from "../src/index.js";
import { client, Fake, respond, type Seen } from "./fake.js";

const SEARCH = {
  request_id: "7c2e5f0a",
  results: [
    {
      title: "Battery plant start pushed back to late 2027",
      url: "https://news.example.com/energy/battery-plant-delay",
      snippet: "The cell maker said commissioning would slip by three quarters…",
      published_at: "2026-08-19T06:12:00Z",
      domain: "example.com",
      language: "en",
      entity: null,
    },
  ],
  entities: [],
};
const FETCH = {
  request_id: "7c2e5f0a",
  status: "success",
  id: "6b81feebde1a4821a125fb307894e7ad",
  url: "https://news.example.com/energy/battery-plant-delay",
  final_url: "https://news.example.com/energy/battery-plant-delay/",
  title: "Battery plant start pushed back to late 2027",
  description: null,
  author: "Jane Doe",
  published_at: "2026-08-19T06:12:00Z",
  language: "en",
  content: "# Battery plant start pushed back to late 2027",
  truncated: false,
  entity: null,
};

function route(request: Seen): Response {
  if (request.url.pathname.endsWith("/search")) return respond(200, SEARCH);
  if (request.url.pathname.endsWith("/fetch")) return respond(200, FETCH);
  return respond(404);
}

test("live search holds to no instant and sends its own fields", async () => {
  const fake = new Fake(route);
  const found = await client(fake)
    .live()
    .search("european battery gigafactory delays", {
      location: "DE",
      publishedAfter: "2026-01-01",
      publishedBefore: "2026-09-01T21:00:00+09:00",
    });

  const seen = fake.last;
  assert.equal(seen.url.href, "https://api.test/v1/search");
  assert.equal(seen.method, "POST");
  assert.equal(seen.headers.get("accept-datetime"), null);
  assert.deepEqual(seen.json(), {
    query: "european battery gigafactory delays",
    location: "DE",
    published_after: "2026-01-01T00:00:00Z",
    published_before: "2026-09-01T12:00:00Z",
  });
  assert.equal(found.asOf, null);
  assert.equal(found.requestId, "7c2e5f0a");
  assert.equal(found.results[0]!.publishedAt!.getTime(), Date.UTC(2026, 7, 19, 6, 12));
  assert.equal(found.results[0]!.text, null);
});

test("a point location goes out as coordinates", async () => {
  const fake = new Fake(route);
  await client(fake).live().search("q", { location: { latitude: 52.52, longitude: 13.405, country: "DE" } });

  assert.deepEqual(fake.last.json().location, { latitude: 52.52, longitude: 13.405, country: "DE" });
});

for (const [maxAge, header] of [
  [0, "max-age=0"],
  [86400, "max-age=86400"],
  [undefined, null],
] as const) {
  test(`live fetch asks for a copy no older than maxAge: ${maxAge}`, async () => {
    const fake = new Fake(route);
    const url = "https://news.example.com/energy/battery-plant-delay";
    const page = await client(fake).live().fetch(url, { maxCharacters: 2000, maxAge });

    const seen = fake.last;
    assert.equal(seen.url.href, "https://api.test/v1/fetch");
    assert.equal(seen.headers.get("accept-datetime"), null);
    assert.equal(seen.headers.get("cache-control"), header);
    assert.deepEqual(seen.json(), { url, max_characters: 2000 });
    assert.equal(page.asOf, null);
    assert.equal(page.status, "success");
    assert.equal(page.author, "Jane Doe");
    assert.equal(page.finalUrl, `${url}/`);
  });
}

for (const maxAge of [-1, 1.5, Number.NaN]) {
  test(`a maxAge not in whole non-negative seconds is refused before sending: ${maxAge}`, async () => {
    const fake = new Fake(route);
    await assert.rejects(() => client(fake).live().fetch("https://example.com/", { maxAge }), InvalidArgumentError);
    assert.equal(fake.seen.length, 0);
  });
}

test("a live call is billed, so retried only when not processed", async () => {
  const fake = new Fake(route, [respond(503), respond(502)]);

  await assert.rejects(client(fake).live().search("q"), /HTTP 502/);

  assert.equal(fake.seen.length, 2);
});

test("the time portal takes no live-only option", async () => {
  const fake = new Fake(route);
  const api = client(fake).timePortal("2026-03-01");

  // @ts-expect-error: location is live-only.
  await assert.rejects(() => api.search("q", { location: "US" }), InvalidArgumentError);
  // @ts-expect-error: publishedBefore is live-only.
  await assert.rejects(() => api.search("q", { publishedBefore: "2025-01-01" }), InvalidArgumentError);
  // @ts-expect-error: maxAge is live-only.
  await assert.rejects(() => api.fetch("https://example.com/", { maxAge: 0 }), InvalidArgumentError);
  assert.equal(fake.seen.length, 0);
});

test("the time portal answers with the live types and its instant", async () => {
  const fake = new Fake(() => respond(200, { as_of: "2026-03-01T00:00:00Z", ...SEARCH }));
  const c = client(fake);
  const held = await c.timePortal("2026-03-01").search("q");
  const live = await c.live().search("q");

  assert.equal(held.asOf!.getTime(), Date.UTC(2026, 2, 1));
  assert.deepEqual(held.results, live.results);
});

for (const call of ["search", "fetch"] as const) {
  test(`a live answer on a time portal route is not the portal's: ${call}`, async () => {
    const fake = new Fake(route);
    const c = client(fake);

    await c.live()[call]("https://example.com/");
    await assert.rejects(c.timePortal("2026-03-01")[call]("https://example.com/"), DecodeError);
    assert.equal(fake.seen.length, 2);
  });
}

/** Searches whichever web it is given, as code written once for both would. */
async function firstUrl(web: Live | TimePortal): Promise<[Date | null, string]> {
  return [web.asOf, (await web.search("q")).results[0]!.url];
}

test("code written once takes either handle", async () => {
  const heldAnswer = { as_of: "2026-03-01T23:59:59Z", ...SEARCH };
  const fake = new Fake((r) => respond(200, r.url.pathname.includes("time-portal") ? heldAnswer : SEARCH));
  const c = client(fake);

  const live = await firstUrl(c.live());
  const held = await firstUrl(c.timePortal("2026-03-01"));

  assert.deepEqual(live, [null, held[1]]);
  assert.equal(held[0]!.getTime(), Date.UTC(2026, 2, 1, 23, 59, 59));
  assert.deepEqual(
    fake.seen.map((r) => r.url.pathname),
    ["/v1/search", "/v1/time-portal/search"],
  );
});

for (const name of ["domains", "excludeDomains", "languages", "categories"]) {
  test(`a bare string for a list is refused live and held: ${name}`, async () => {
    const fake = new Fake(route);
    const c = client(fake);
    for (const web of [c.live(), c.timePortal("2026-03-01")]) {
      await assert.rejects(() => web.search("q", { [name]: "reuters.com" } as never), (e) => e instanceof InvalidArgumentError && e.message.includes(name));
    }
    assert.equal(fake.seen.length, 0);
  });
}
