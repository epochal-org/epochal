# epochal-mcp

An [MCP](https://modelcontextprotocol.io) server that gives an agent [Epochal](https://epochal.com)'s
`web_search` and `web_fetch`, over the live web or through the Time Portal, which holds both to one
past instant. The agent sees the same two tools either way, and picks neither the mode, the instant
nor the API key. Through the Time Portal it never sees anything published or crawled after the
instant: answers reach it without timestamps. Over the live web, answers carry each page's
published date.

It is a command, `epochal-mcp`, and a library for serving the same tools from your own Rust
program.

## Setup

```sh
cargo install epochal-mcp   # or, from a clone of this repo: cargo install --path mcp
export EPOCHAL_API_KEY=...  # from https://console.epochal.com/keys
```

Requires Rust 1.88 or later. `EPOCHAL_BASE_URL` overrides the API address (default
`https://api.epochal.com`), and `RUST_LOG` sets the log filter for stderr.

## Running it

```sh
# The live web, over stdio, for a client that starts the server itself:
epochal-mcp --live

# Held to an instant, over streamable HTTP at http://127.0.0.1:8788/mcp:
epochal-mcp --time-portal 2025-03-12T12:00:00Z --serve http:8788
```

- Name the mode, `--live` or `--time-portal`; there is no default, so a server meant to be held to
  the past never serves today's web by an omission. `--time-portal` takes RFC 3339, an HTTP-date,
  or `YYYY-MM-DD`, which means 23:59:59 that UTC day.
- `--serve http:PORT` listens on 127.0.0.1 only; `http:HOST:PORT` listens on `HOST`. The endpoint
  answers only loopback `Host` names, which keeps web pages from reaching it by DNS rebinding; add
  others with `--allow-host`.
- Responses carry no `Date` header, so a client held to the past isn't told today's date.

To use it from Claude Code, which starts the server itself, give each server its own name so the
two can coexist:

```sh
claude mcp add epochal-live -e EPOCHAL_API_KEY="$EPOCHAL_API_KEY" -- epochal-mcp --live
claude mcp add epochal-2025-03-12 -e EPOCHAL_API_KEY="$EPOCHAL_API_KEY" -- epochal-mcp --time-portal 2025-03-12
```

An agent connected to both sees two sets of the same tools. To hold an agent to the past, connect it
to the Time Portal server only.

## Tools

| Tool | Arguments | Returns |
|---|---|---|
| `web_search` | `query`; `num_results` (1-20, default 10); `domains`; `max_snippet_characters` (1-10,000, the most characters in each snippet) | Each result's title, URL and snippet; over the live web, its published date too |
| `web_fetch` | `url`; `max_characters` (1-100,000, default 20,000) | The page's title, URL and content as text, at most 100,000 characters; over the live web, its published date too |

The tools and their arguments are the same in both modes. The API's live-only options (search's
`location` and `published_before`, fetch's `max_age`) are left out, so an agent's calls mean the
same thing whichever mode serves it.

## As a library

```sh
cargo add epochal-mcp
cargo add tokio --features macros,rt-multi-thread
```

```rust,no_run
use epochal_mcp::{Tools, parse_as_of};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let as_of = parse_as_of("2025-03-12")?;
    let tools = Tools::time_portal(as_of) // or Tools::live()
        .with_observer(|call| eprintln!("{call:?}"))
        .build()?;
    tools.serve_stdio().await?;
    Ok(())
}
```

`Tools::serve_http(listener)` serves streamable HTTP at `/mcp` on a `TcpListener`, and
`Tools::http_router()` is the same endpoint as an [`axum`](https://crates.io/crates/axum) `Router`
to mount in your own app. `with_observer` sees each web call with its full answer, before the
agent sees it (through the Time Portal, without dates). A `ToolCall` serializes as its `tool`,
its `request`, and either its `response` or, if the call failed, its `error`:

```json
{"tool": "search", "request": {"query": "q"}, "error": "web_search failed: No key matches that token."}
```

License: Apache-2.0.
