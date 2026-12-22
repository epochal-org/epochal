# epochal-cli

Official CLI for [Epochal](https://epochal.com): search and fetch the web (live or via Time Portal) and run coding agents inside Time Portal sandboxes.

For full usage, environment variables, sandbox flags, and agent harness docs, see [docs.epochal.com/docs/clients/cli](https://docs.epochal.com/docs/clients/cli).

## Install

```sh
cargo install epochal-cli
export EPOCHAL_API_KEY=...
```

Prebuilt binaries are also available on [GitHub Releases](https://github.com/epochal-org/epochal/releases/latest). Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys).

## Quickstart

```sh
# Live web
epochal live search "fed rate decision"
epochal live fetch https://www.federalreserve.gov/

# Time Portal
epochal time-portal search "fed rate decision" --as-of 2025-03-12
EPOCHAL_LLM_BASE_URL=https://api.anthropic.com EPOCHAL_LLM_API_KEY=... \
  epochal time-portal run --model claude-sonnet-5-5 --as-of 2025-03-12 \
  "Summarize the Fed's latest rate decision"
```

See [docs.epochal.com/docs/clients/cli](https://docs.epochal.com/docs/clients/cli) for all options and flags.

## License

Apache-2.0
