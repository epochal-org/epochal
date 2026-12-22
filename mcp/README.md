# epochal-mcp

Local [MCP](https://modelcontextprotocol.io) server and Rust library exposing Epochal `web_search` and `web_fetch` tools (live web or Time Portal).

For full setup instructions (including Hosted MCP, Claude Code config, HTTP transport, and tool schemas), see [docs.epochal.com/docs/clients/mcp-local](https://docs.epochal.com/docs/clients/mcp-local).

## Install

```sh
cargo install epochal-mcp
export EPOCHAL_API_KEY=...
```

Prebuilt binaries are also available on [GitHub Releases](https://github.com/epochal-org/epochal/releases/latest). Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys).

## Quickstart

```sh
# Live web (stdio)
epochal-mcp --live

# Time Portal (stdio or streamable HTTP)
epochal-mcp --time-portal 2025-03-12
epochal-mcp --time-portal 2025-03-12 --serve http:8788
```

As a Rust library:

```rust,no_run
use epochal_mcp::{Tools, parse_as_of};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tools = Tools::time_portal(parse_as_of("2025-03-12")?).build()?;
    tools.serve_stdio().await?;
    Ok(())
}
```

See [docs.epochal.com](https://docs.epochal.com) for full documentation.

## License

Apache-2.0
