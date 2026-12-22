# epochal-api

Official Rust client for the [Epochal](https://epochal.com) API.

For full guides, API reference, entities, and sandboxes, see [docs.epochal.com](https://docs.epochal.com) (especially the [SDK guide](https://docs.epochal.com/docs/clients/sdks)).

## Install

```sh
cargo add epochal-api
cargo add tokio --features macros,rt-multi-thread
export EPOCHAL_API_KEY=...
```

Requires Rust 1.88+. Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys). For higher-level sandbox helpers (polling, retries, file transfers, port forwarding), use [`epochal-sandbox`](https://crates.io/crates/epochal-sandbox).

## Quickstart

```rust,no_run
use epochal_api::chrono::{TimeZone, Utc};
use epochal_api::web::{FetchRequest, SearchRequest};
use epochal_api::Client;

#[tokio::main]
async fn main() -> Result<(), epochal_api::Error> {
    let client = Client::builder().build()?;

    // Live web
    let live = client.live().search(&SearchRequest::new("fed rate decision")).await?;
    println!("{:?}", live.results.first().map(|r| &r.url));

    // Time Portal (web as of 2025-03-12)
    let as_of = Utc.with_ymd_and_hms(2025, 3, 12, 23, 59, 59).unwrap();
    let portal = client.time_portal(as_of);
    let found = portal.search(&SearchRequest::new("fed rate decision")).await?;
    let page = portal.fetch(&FetchRequest::new("https://www.federalreserve.gov/")).await?;
    println!("{:?} {}", found.results.first().map(|r| &r.url), page.title);
    Ok(())
}
```

See [docs.epochal.com](https://docs.epochal.com) for guides and API reference, or browse the modules below for Rust types and methods.

## License

Apache-2.0
