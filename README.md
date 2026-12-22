# Epochal

Official clients for the [Epochal](https://epochal.com) API: TypeScript, Python, and Rust SDKs, a local MCP server, and a CLI.

For full documentation, guides, and API reference, see [docs.epochal.com](https://docs.epochal.com) ([Clients](https://docs.epochal.com/docs/clients)).

## Packages

| Package | Registry | Directory | Description |
| --- | --- | --- | --- |
| `@epochal-org/sdk` | [npm](https://www.npmjs.com/package/@epochal-org/sdk) | [`typescript/`](typescript) | TypeScript / JavaScript API client |
| `epochal-api` | [PyPI](https://pypi.org/project/epochal-api/) / [crates.io](https://crates.io/crates/epochal-api) | [`python/api/`](python/api), [`api/`](api) | Python and Rust API clients |
| `epochal-sandbox` | [PyPI](https://pypi.org/project/epochal-sandbox/) / [crates.io](https://crates.io/crates/epochal-sandbox) | [`python/sandbox/`](python/sandbox), [`sandbox/`](sandbox) | Python and Rust Time Portal sandbox SDKs |
| `epochal-mcp` | [crates.io](https://crates.io/crates/epochal-mcp) | [`mcp/`](mcp) | Local MCP server (`web_search`, `web_fetch`) |
| `epochal-cli` | [crates.io](https://crates.io/crates/epochal-cli) | [`cli/`](cli) | CLI for live/Time Portal search, fetch, and agent runs |

All clients read `EPOCHAL_API_KEY` (create one at [console.epochal.com/keys](https://console.epochal.com/keys)). Runnable blog-post scripts live in [`examples/`](examples).

## Development

Rust and Python build and test with [Bazel](https://bazel.build) (install [Bazelisk](https://github.com/bazelbuild/bazelisk) as `bazel`), and TypeScript builds with npm:

```sh
bazel test --config=lint //...
cd typescript && npm ci && npm test && npm run build
```

Cargo and [uv](https://docs.astral.sh/uv/) also work for local iteration (`cargo test --workspace`, `cd python && uv run pytest`). After changing a Python dependency, run `uv lock` and regenerate `python/requirements_lock.txt`. After editing an async sandbox or sync API module in Python, run `uv run python scripts/unasync.py`.

## License

Apache-2.0
