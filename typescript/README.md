# @epochal-org/sdk

Official TypeScript and JavaScript SDK for the [Epochal](https://epochal.com) API.

For full guides, API reference, entities, sandboxes, and error handling, see [docs.epochal.com](https://docs.epochal.com) (especially the [SDK guide](https://docs.epochal.com/docs/clients/sdks)).

## Install

```sh
npm install @epochal-org/sdk
export EPOCHAL_API_KEY=...
```

Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys). Works on Node.js 18+, Deno, Bun, and any runtime with global `fetch` (ESM and CommonJS, zero dependencies). Keep your API key server-side.

## Quickstart

```ts
import { Epochal } from "@epochal-org/sdk";

const client = new Epochal();

// Live web
const live = await client.live().search("fed rate decision");
console.log(live.results[0]?.url);

// Time Portal (web as of 2025-03-12)
const portal = client.timePortal("2025-03-12");
const found = await portal.search("fed rate decision");
const page = await portal.fetch("https://example.com/news");
console.log(found.results[0]?.url, page.title);
```

See [docs.epochal.com](https://docs.epochal.com) for everything else: search and fetch options, Time Portal sandboxes, typed World entities, retries, and configuration.

## License

Apache-2.0
