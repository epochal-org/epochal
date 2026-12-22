# Epochal

Clients for the [Epochal](https://epochal.com) API: Rust crates, Python packages, a TypeScript
package, an MCP server and a CLI. `epochal-api` and `epochal-sandbox` are on both crates.io and
PyPI under those names; `@epochal-org/sdk` is on npm; `epochal-mcp` and `epochal-cli` are Rust
only.

They serve the web two ways. **Live** search and fetch read the web as it is now. The **Time
Portal** serves the web, and Linux sandboxes, as they stood at a past instant. Search and fetch
return only what was published and crawled by then; a sandbox's clock starts there and its network
sees nothing later. Use it to test an agent or a forecast against the past, with nothing from after
that instant leaking in.

Every package names the mode in every call, and offers the same search and fetch in both: they
take the same requests and return the same types, so the Time Portal is the same call held to an
instant.

| | Live | Time Portal |
|---|---|---|
| Python | `client.live().search(...)`, `.fetch(...)` | `client.time_portal(as_of).search(...)`, `.fetch(...)` |
| TypeScript | `client.live().search(...)`, `.fetch(...)` | `client.timePortal(asOf).search(...)`, `.fetch(...)` |
| Rust | `client.live().search(&req)`, `.fetch(&req)` | `client.time_portal(as_of).search(&req)`, `.fetch(&req)` |
| MCP | `epochal-mcp --live` | `epochal-mcp --time-portal <as_of>` |
| CLI | `epochal live search\|fetch ...` | `epochal time-portal search\|fetch ... --as-of <as_of>` |

A few options exist only live, where they mean something: search's `location` and
`published_before` (the Time Portal's instant already bounds what it returns), and fetch's
`max_age`, how old a cached copy may be. The SDKs take them; the MCP tools and the CLI offer the
same options in both modes, so they leave them out. Sandboxes (`client.time_portal(as_of)`'s
sandbox calls, `Sandbox.time_portal(as_of)`) and agent runs (`epochal time-portal run`) are Time
Portal only: a box's clock and network are held to an instant.

| Directory | Package | What it is |
|---|---|---|
| [`api/`](api) | `epochal-api` (Rust) | One method per API call: live web search and fetch; for the Time Portal, the same, and the raw sandbox calls |
| [`sandbox/`](sandbox) | `epochal-sandbox` (Rust) | Sandboxes: build one, run commands, move files, serve its ports from your machine |
| [`mcp/`](mcp) | `epochal-mcp` (Rust) | `epochal-mcp`, an MCP server giving an agent `web_search` and `web_fetch`, live or at an instant |
| [`cli/`](cli) | `epochal-cli` (Rust) | `epochal`: search and fetch from the shell, live or at an instant, and agent runs in a sandbox |
| [`python/api/`](python/api) | `epochal-api` (Python) | The API client, sync and async |
| [`python/sandbox/`](python/sandbox) | `epochal-sandbox` (Python) | Sandboxes, sync and async, with examples |
| [`typescript/`](typescript) | `@epochal-org/sdk` (npm) | The API client for Node.js 18+, Deno, Bun and browsers |
| [`examples/`](examples) | | Experiments from our blog posts, each one script |

The pieces stack: the sandbox crates call the API crates; the MCP server uses the Rust API crate;
the CLI uses all three Rust crates. Each directory's README has its setup and examples.

## Quick start

Every package reads your API key from `EPOCHAL_API_KEY`; create one at
https://console.epochal.com/keys. `EPOCHAL_BASE_URL` overrides the API address (default
`https://api.epochal.com`). An instant written as a bare day, `2025-03-12`, means 23:59:59 UTC that
day, as the API reads it.

```sh
export EPOCHAL_API_KEY=...

# From the shell:
cargo install --path cli
epochal live search "fed rate decision"
epochal time-portal search "fed rate decision" --as-of 2025-03-12
EPOCHAL_LLM_BASE_URL=https://api.anthropic.com EPOCHAL_LLM_API_KEY=... \
  epochal time-portal run --model claude-sonnet-5-5 --as-of 2025-03-12 \
  "Summarize the Fed's latest rate decision"

# As an MCP server for your agent:
cargo install --path mcp
epochal-mcp --live                                        # the live web, over stdio
epochal-mcp --time-portal 2025-03-12 --serve http:8788   # streamable HTTP at /mcp

# From Python:
pip install epochal-api
python -c 'from epochal.api import Client
with Client() as client:
    print(client.live().search("fed rate decision").results[0].url)
    print(client.time_portal("2025-03-12").search("fed rate decision").results[0].url)'
pip install epochal-sandbox
python -c 'from epochal.sandbox import Sandbox
with Sandbox.time_portal("2025-03-12").build() as box:
    print(box.command(["date", "-u"]).output().text)'

# From TypeScript or JavaScript:
npm install @epochal-org/sdk
node --input-type=module -e 'import { Epochal } from "@epochal-org/sdk";
const client = new Epochal();
console.log((await client.live().search("fed rate decision")).results[0].url);
console.log((await client.timePortal("2025-03-12").search("fed rate decision")).results[0].url);'
```

From Rust, `cargo add epochal-sandbox` (or `-api`); [`sandbox/`](sandbox) and
[`api/`](api) have complete examples.

## Development

The repository is one [Bazel](https://bazel.build) workspace, and CI builds and tests with it.
Install [Bazelisk](https://github.com/bazelbuild/bazelisk) as `bazel`; it fetches the Bazel that
`.bazelversion` names, and Bazel fetches Rust 1.88 and Python 3.9, 3.11 and 3.14 itself. On
Windows it compiles C with clang-cl, so install LLVM alongside the Visual Studio build tools.

```sh
bazel test //...                          # every Rust and Python test, on every Python
bazel test --config=lint //...            # the same, with clippy and rustfmt
bazel test //python:python_3.14           # ruff, mypy and pytest on one Python
bazel build -c opt //cli:epochal //mcp:epochal-mcp
bazel build //python/api:dist //python/sandbox:dist   # the sdists and wheels
```

The TypeScript package builds with npm, outside Bazel: in `typescript/`, `npm ci`, then
`npm test` (which also checks `src/entities.ts` against `spec/entities.json`) and `npm run build`.

`Cargo.toml`, `Cargo.lock` and `python/pyproject.toml` stay the source of truth for dependencies,
versions and lints, so Cargo and [uv](https://docs.astral.sh/uv/) still work for a quick loop:

```sh
cargo test --workspace
cd python && uv run pytest
uv run python scripts/unasync.py  # after editing an async module or the sync client
```

Bazel reads the Rust dependencies from `Cargo.lock` directly. After a change to a Python
dependency, run `uv lock` and then the command at the top of `python/requirements_lock.txt`; CI
fails if either is stale.

Each Python package has one hand-written flavour and one generated by `scripts/unasync.py`: the
async sandbox and the blocking API client are the sources. A test fails if a generated file is
stale.

Tests run against fake API servers in-process, so they need no key and no network.

## License

Apache-2.0.
