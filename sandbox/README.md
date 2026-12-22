# epochal-sandbox

Official Rust SDK for [Epochal](https://epochal.com) Time Portal sandboxes.

For full guides, sandbox images, networking, limits, and API reference, see [docs.epochal.com](https://docs.epochal.com) (especially the [SDK guide](https://docs.epochal.com/docs/clients/sdks) and [Sandbox API docs](https://docs.epochal.com/docs/time-portal/sandbox)).

## Install

```sh
cargo add epochal-sandbox
cargo add tokio --features macros,rt-multi-thread
export EPOCHAL_API_KEY=...
```

Requires Rust 1.88+. Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys).

## Quickstart

```rust,no_run
use epochal_sandbox::chrono::{TimeZone, Utc};
use epochal_sandbox::{Network, Sandbox};

#[tokio::main]
async fn main() -> Result<(), epochal_sandbox::Error> {
    let as_of = Utc.with_ymd_and_hms(2025, 3, 12, 23, 59, 59).unwrap();
    let sandbox = Sandbox::time_portal(as_of)
        .with_network(Network::TimePortal)
        .build()
        .await?;

    let out = sandbox.command(["date", "-u"]).output().await?;
    println!("{}", String::from_utf8_lossy(&out.stdout));

    sandbox.files().upload_dir("./src", "/home/epochal/src").await?;
    sandbox.terminate().await?;
    Ok(())
}
```

See [docs.epochal.com](https://docs.epochal.com) for guides and API reference, or browse the crate items below for Rust types and methods.

## License

Apache-2.0
