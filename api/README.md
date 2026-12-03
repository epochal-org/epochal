# epochal-api

Rust client for the [Epochal](https://epochal.com) API: web search and web fetch over the live web,
and the Time Portal, which holds web search, web fetch and sandboxes to a past instant, so nothing
published or crawled after it is used.

Each method is one API call. Waiting, polling and retries are left to the caller; for sandboxes
that do all three, use [`epochal-sandbox`](https://crates.io/crates/epochal-sandbox).

## Setup

```sh
cargo add epochal-api
cargo add tokio --features macros,rt-multi-thread
export EPOCHAL_API_KEY=...   # from https://console.epochal.com/keys
```

Requires Rust 1.88 or later. The client reads `EPOCHAL_API_KEY`, and `EPOCHAL_BASE_URL` if set
(default `https://api.epochal.com`); `Client::builder().with_api_key(...)` and `.with_base_url(...)`
override them.

## Example

```rust,no_run
use std::time::Duration;

use epochal_api::chrono::{TimeZone, Utc};
use epochal_api::web::{FetchRequest, Location, PageStatus, SearchRequest};
use epochal_api::Client;

#[tokio::main]
async fn main() -> Result<(), epochal_api::Error> {
    let client = Client::builder().build()?;

    // The live web.
    let live = client.live();
    let mut search = SearchRequest::new("fed rate decision");
    search.location = Some(Location::Country("US".into()));
    for hit in &live.search(&search).await?.results {
        println!("{} {} {:?}", hit.title, hit.url, hit.published_at);
    }
    let mut fresh = FetchRequest::new("https://www.federalreserve.gov/");
    fresh.max_age = Some(Duration::from_secs(3600));
    println!("{}", live.fetch(&fresh).await?.title);

    // The same calls, held to an instant.
    let as_of = Utc.with_ymd_and_hms(2025, 3, 12, 0, 0, 0).unwrap();
    let portal = client.time_portal(as_of);

    let found = portal.search(&SearchRequest::new("fed rate decision")).await?;
    for hit in &found.results {
        println!("{} {}", hit.title, hit.url);
        if let Some(entity) = &hit.entity {
            println!("  {}: {:?}", entity.kind, entity.typed());
        }
    }

    let mut read = FetchRequest::new("https://www.federalreserve.gov/");
    read.max_characters = Some(2_000);
    let page = portal.fetch(&read).await?;
    match page.status {
        PageStatus::Success => println!("{}", page.content),
        _ => println!("not read: {:?}", page.page_error),
    }
    Ok(())
}
```

## What's in it

`Client` holds the key and the connection pool; each way the API serves the web is a handle from
it, `client.live()` or `client.time_portal(as_of)`.

- **Live web:** `client.live()` returns a `live::Live`, whose `search` and `fetch` (a page as
  markdown, with its metadata) read the web as it is now. The request and response types, shared
  with the time portal, are in `web`. `SearchRequest` has `location` (`Location::Country` or
  `Location::Point`) and `published_before`, and `FetchRequest` has `max_age`, how old a cached
  copy may be (`Duration::ZERO` reads the page fresh); these three are for the live web only.
- **Time Portal:** `client.time_portal(as_of)` returns a `TimePortal` held to `as_of`, whose
  methods are the time portal's calls. Its `search` and `fetch` take the same `SearchRequest` and
  `FetchRequest` and return the same `SearchResponse` and `FetchResponse`, with `as_of` set (it is
  `None` from the live web); they refuse the live-only fields with `Error::InvalidArgument`, before
  any request. `page` returns the archived document itself. `time_portal::web` re-exports the
  shared types beside `Document`.
- **Either:** `Live` and `TimePortal` both implement `web::Web` (`search`, `fetch` and `as_of`,
  `None` for the live web), so code written once, such as `async fn research(web: &impl Web)`,
  takes either.
- **Pages:** a page that could not be read is `Ok`, with `status` `PageStatus::Error` and the
  site's reason in `page_error`.
- **Entities:** a `search` result that is a `https://world.epochal.com/` page carries its entity in
  `results[i].entity` (`None` on every other result), and `fetch` returns such a page's entity in
  `entity`. `SearchResponse.entities` is reserved; entities come on `results[i].entity`.
  `entity.properties` is the JSON as sent; `entity.typed()` reads it into a `TypedEntity`: one model
  per public type (organization, person, place, crypto, weather) from `entities`, or
  `TypedEntity::Unknown` with the JSON for a type, or a `schema_version` of one, this version
  doesn't model. Their enums are open: a new value is `Other(value)`.
- **Sandboxes:** `create_sandbox`, `get_sandbox`, `list_sandboxes`, `terminate_sandbox`,
  `start_exec`, `read_exec_output`, `send_exec_input`, `stat_file`, `list_files`, `read_file`,
  `write_file` and `remove_file`. Types are in `time_portal::sandbox`. `create_sandbox` makes a box
  held to the portal's `as_of`; the other calls name a box by id, and it keeps its own instant. A
  call that waits, such as `get_sandbox` with a `wait`, is held for at most `MAX_WAIT` (55 s).
  `create_sandbox` and `start_exec` send an `Idempotency-Key`: the request's own, or else a fresh
  `idempotency_key()`. To retry one without making a second box or running the command twice, set
  the key once and send it with every attempt.
- **Errors:** every call returns `Error`: `MissingApiKey`, `InvalidArgument` (refused before any
  request), `Transport`, `Api` (with `status`, `kind`, `message`, `request_id`, `retry_after`) and
  `Decode`.
- **Newer servers:** a search category this version doesn't name is `Category::Other(name)`, and
  `SearchRequest` and `FetchRequest` have an `extra` map of fields sent as given, so a new search
  or fetch option needs no new release.
- **Connections:** `Client`, `Live` and `TimePortal` are cheap to clone, and clones share one
  connection pool. Redirects are never followed, so the key never leaves for another host.

`chrono` is re-exported, so `as_of` instants need no extra dependency.

License: Apache-2.0.
