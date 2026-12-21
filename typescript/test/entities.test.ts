// `typed` on the guide's example of each type, from spec/examples, as a fetch returns it.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { type Entity, typed } from "../src/index.js";
import { AS_OF, client, Fake, respond } from "./fake.js";

const EXAMPLES = new URL("../../../spec/examples/", import.meta.url);

function example(kind: string): Record<string, unknown> {
  return JSON.parse(readFileSync(new URL(`${kind}.json`, EXAMPLES), "utf8"));
}

/** The entity a fetch of its world page returns. */
async function fetched(sent: Record<string, unknown>): Promise<Entity> {
  const fake = new Fake(() =>
    respond(200, {
      as_of: AS_OF,
      request_id: "r",
      url: sent.id,
      final_url: sent.id,
      title: "",
      content: "",
      truncated: false,
      entity: sent,
    }),
  );
  const page = await client(fake).timePortal(AS_OF).fetch(String(sent.id));
  assert.ok(page.entity);
  return page.entity;
}

const kinds = readdirSync(EXAMPLES).map((f) => f.replace(/\.json$/, ""));

test("there is an example of every type this version models", () => {
  assert.deepEqual(kinds.sort(), ["crypto", "organization", "person", "place", "sports", "stock", "weather"]);
});

for (const kind of kinds) {
  test(`the ${kind} example reads as its type, with its properties as sent`, async () => {
    const sent = example(kind);
    const entity = await fetched(sent);
    const t = typed(entity);

    assert.ok(t.known);
    assert.equal(t.type, kind);
    assert.equal(entity.id, sent.id);
    assert.equal(entity.updatedAt.getTime(), Date.parse(String(sent.updated_at)));
    assert.deepEqual(t.properties, sent.properties);
  });
}

test("an organization's fields read by their documented names", async () => {
  const t = typed(await fetched(example("organization")));

  assert.ok(t.known && t.type === "organization");
  assert.equal(t.properties.name, "Adobe");
  assert.equal(t.properties.founded_year, 1982);
  assert.equal(t.properties.headquarters?.city, "San Jose");
  assert.equal(t.properties.funding_rounds[0]?.round_type, "series_unknown");
});

test("a weather reading's fields read by their documented names", async () => {
  const t = typed(await fetched(example("weather")));

  assert.ok(t.known && t.type === "weather");
  assert.equal(t.properties.name, "New York City");
  assert.equal(t.properties.current?.temperature.c, 8.3);
  assert.equal(t.properties.today?.status, "preliminary");
});

test("a type, or a layout, this version doesn't model is unknown, with its properties as sent", async () => {
  const comet = await fetched({ ...example("place"), type: "comet" });
  const later = await fetched({ ...example("place"), schema_version: 2 });

  for (const entity of [comet, later]) {
    const t = typed(entity);
    assert.equal(t.known, false);
    assert.equal(t.type, entity.type);
    assert.equal(t.schemaVersion, entity.schemaVersion);
    assert.deepEqual(t.properties, example("place").properties);
  }
});
