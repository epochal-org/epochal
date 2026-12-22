# Changelog

Every package in this repository shares one version. Each release lists what changed for users,
grouped by package, breaking changes first.

## v0.3.1

Simplified package READMEs and crate docs across npm, PyPI, crates.io, and docs.rs to be shorter and link to [docs.epochal.com](https://docs.epochal.com). No runtime or API changes.

## v0.3.0

A TypeScript client on npm, and the Python packages now run on Python 3.9 and later.

### Rust

- `epochal-api`: the docs name `credential_revoked`, a sandbox ended because the API key that
  created it was revoked or its creator left the organization, among a sandbox's error types.

### Python

- `epochal-api` and `epochal-sandbox` support Python 3.9 and later, down from 3.11.4. Nothing
  else changes for users; behavior is the same on every supported version.
- `epochal-api`: the docs name `credential_revoked` among a sandbox's error types.

### TypeScript

- `@epochal-org/sdk`, the new TypeScript client on npm: live and Time Portal search and fetch,
  the archived `page`, and the raw sandbox calls, with the Python client's retry policy and error
  types. No dependencies; runs on Node.js 18 or later, Deno, Bun and browsers, as ES modules or
  CommonJS, with types. This is the first version published from CI, with npm provenance.

## v0.2.2

The MCP server's `web_search` takes `max_snippet_characters`, the most characters in each result's
snippet. The Rust and Python libraries are unchanged; their versions move with the release.

### Rust

- `epochal-mcp`: `web_search` takes an optional `max_snippet_characters`, 1 to 10,000; a value
  outside that range is clamped to it. Left unset, each snippet is sized to its page, as before.

## v0.2.1

A sandbox's `time_portal_clock`, the clock Time Portal reads its web pages and package mirrors
at: `fixed`, the default, stays at `as_of`; `advancing` moves forward with the time elapsed in the
sandbox. It goes only with the `time-portal` network, and is sent only when set, so a create that
leaves it unset sends the same request as before. A sandbox's own clock runs either way. Price and
weather histories can also come in weekly or monthly rows.

### Rust

- `epochal-api`: `time_portal::sandbox::TimePortalClock` (`Fixed`, `Advancing`, `Unknown` for a
  clock from a newer server), `SandboxCreateRequest::time_portal_clock` and
  `SandboxInfo::time_portal_clock`, `None` off the time-portal network or from a server that does
  not say. Creating with `Unknown` is refused with `Error::InvalidArgument`, before any request.
- `epochal-api`: `entities::SeriesInterval` (`Day`, `Week`, `Month`, `Other` for a value this
  version does not name) is the span of a history's rows: `CryptoPriceHistory::interval`,
  `StockPriceHistory::interval` and `WeatherProperties::days_interval`, `None` for daily rows.
  `CryptoDailyBar`, `DailyBar` and `WeatherDay` gain `end_date` (a row's last day; `date` is its
  first), `n_days` and `partial`, `None` on a daily row.
- `epochal-sandbox`: `SandboxBuilder::with_time_portal_clock` and `Sandbox::time_portal_clock`;
  `TimePortalClock` is re-exported.

### Python

- `epochal-api`: `TimePortalClock` in `epochal.api.time_portal`,
  `create_sandbox(time_portal_clock=...)` and `SandboxInfo.time_portal_clock`, `None` off the
  time-portal network or from a server that does not say. A clock the SDK does not know is refused
  with `InvalidArgumentError`.
- `epochal-api`: the same history rows: `entities.SeriesInterval`, `interval` on
  `CryptoPriceHistory` and `StockPriceHistory`, `days_interval` on `WeatherProperties`, and
  `end_date`, `n_days` and `partial` on `CryptoDailyBar`, `DailyBar` and `WeatherDay`. Each
  defaults to `None` and comes after the existing fields, so positional construction still works.
- `epochal-sandbox`: `SandboxBuilder.with_time_portal_clock` (and the async twin);
  `TimePortalClock` is exported from `epochal.sandbox`. It requires `epochal-api` 0.2.1.

## v0.2.0

Live web search and fetch, beside the Time Portal. The Time Portal's search and fetch take and
return the same types, so code that reads results works on either.

### Breaking

- `SearchResponse.as_of` and `FetchResponse.as_of` are optional: set by the Time Portal, `None`
  from the live web. Rust: `Option<String>`, was `String`. Python: `datetime | None`, now the
  last field of each dataclass, after the ones without a default.

### Rust

- `epochal-api`: `client.live()` returns a `live::Live`, whose `search` and `fetch` call the live
  web, beside `client.time_portal(as_of)`. Both implement the new `web::Web` trait (`search`,
  `fetch`, `as_of`), for code that takes either. The types they share are in the new `web`
  module, which `time_portal::web` re-exports; `SearchRequest` gains `location`
  (`Location::Country` or `Location::Point`) and `published_before`, and `FetchRequest` gains
  `max_age`, sent as `Cache-Control: max-age`. `TimePortal::search` and `TimePortal::fetch` refuse
  these three with `Error::InvalidArgument`, before any request. `entities` moves to the crate root;
  `time_portal::entities` still names it. `ClientBuilder::build` refuses a base URL that is not
  `http://` or `https://`, as the Python client does, instead of failing each call.
- `epochal-api`: `Entity::typed` reads `stock` and `sports` entities into the new
  `TypedEntity::Stock` (`StockProperties`) and `TypedEntity::Sports` (`SportsProperties`); they
  were `TypedEntity::Unknown`.
- `epochal-mcp`: `epochal-mcp --live` serves the live web. The mode is named, `--live` or
  `--time-portal <INSTANT>`; giving neither is an error, so a server meant to be held to the past
  never serves today's web by an omission. An instant after now is refused at startup, by
  `epochal-mcp --time-portal` and `epochal time-portal --as-of` alike, rather than on every call. In the library, `Tools::live()` builds the tools
  over the live web, and `Tools::as_of` says which mode they are in. Both modes list the same
  tools; live answers show each page's published date.
- `epochal-cli`: `epochal live search` and `epochal live fetch` read the live web, with the same
  flags and output as `epochal time-portal search` and `fetch`, less `--as-of`. `run` stays under
  `time-portal`.

### Python

- `epochal-api`: `client.live()` returns a `Live` (`AsyncLive` from an `AsyncClient`), whose
  `search` and `fetch` call the live web with the same arguments as the Time Portal's plus
  `location` (a country code or a `Location` point) and `published_before` on search, and
  `max_age` on fetch. Like `TimePortal` it has `as_of`, always `None`. `Live` is in the new
  `epochal.api.live` module, and the types it shares with the time portal in the new
  `epochal.api.web`; `epochal.api.time_portal` still exports them.
- `epochal-api`: `search` refuses a bare `str` for `domains`, `exclude_domains`, `languages` or
  `categories` with `InvalidArgumentError`; it was sent one character per entry.
- `epochal-api`: `Entity.typed` reads `stock` and `sports` entities into the new
  `StockProperties` and `SportsProperties`; they were `UnknownProperties`.
- `epochal-sandbox`: requires `epochal-api` 0.2.

## v0.1.3

One Rust fix. No changes to the Python packages or the binaries.

### Rust

- `epochal-sandbox`: `Files::upload_file` and `Files::upload_dir` now return a `Send` future
  when the call borrows the sandbox, so they work inside `#[async_trait]` methods and other
  boxed `Send` futures. In v0.1.2 such a call failed to compile with "one type is more general
  than the other".

## v0.1.2

No changes to the crates, the Python packages or the binaries since v0.1.1. This release rebuilds
them from the repository's current history, so each package's source link and build provenance
name a commit on `main`.

## v0.1.1

No changes to the crates, the Python packages or the binaries since v0.1.0.

This is the first release built by the release workflow. Prebuilt `epochal` and `epochal-mcp`
binaries are attached to the GitHub release with build provenance, and the packages are published
from GitHub Actions through trusted publishing.

## v0.1.0

First release of the Epochal SDKs. Their one module is the **Time Portal**: web search, web fetch
and Linux sandboxes held to a past instant, so nothing published or crawled after it is seen.

### Rust

- `epochal-api`: client for the Epochal API, one method per call: Time Portal web search and
  fetch, typed entities, and the raw sandbox calls.
- `epochal-sandbox`: build Time Portal sandboxes, run commands, move files and serve their ports
  from your machine, with retries on transient failures.
- `epochal-mcp`: MCP server, over stdio or streamable HTTP, giving an agent `web_search` and
  `web_fetch` at a fixed instant; also a library for serving the same tools from your program.
- `epochal-cli`: the `epochal` command. `epochal time-portal run` runs an agent in a sandbox
  with its built-in harness or Claude Code, Codex or Grok Build; `search` and `fetch` query the
  web from the shell.

### Python

- `epochal-api`: the API client, sync and async.
- `epochal-sandbox`: sandboxes, sync and async, with examples for running an agent and forwarding
  a port.
