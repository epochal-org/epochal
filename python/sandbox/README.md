# epochal-sandbox

Official Python SDK for [Epochal](https://epochal.com) Time Portal sandboxes.

For full guides, sandbox images, networking, limits, and API reference, see [docs.epochal.com](https://docs.epochal.com) (especially the [SDK guide](https://docs.epochal.com/docs/clients/sdks) and [Sandbox API docs](https://docs.epochal.com/docs/time-portal/sandbox)).

## Install

```sh
pip install epochal-sandbox
export EPOCHAL_API_KEY=...
```

Requires Python 3.9+. Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys).

## Quickstart

```python
from epochal.sandbox import Network, Sandbox

with Sandbox.time_portal("2025-03-12").with_network(Network.TIME_PORTAL).build() as sandbox:
    print(sandbox.command(["date", "-u"]).output().text)

    sandbox.files.upload_dir("./src", "/home/epochal/src")
    sandbox.command(["python3", "analyze.py"]).with_cwd("/home/epochal/src").output(check=True)
    sandbox.files.download_dir("/home/epochal/out", "./out")
```

`AsyncSandbox` provides the same API for `asyncio`.

See [docs.epochal.com](https://docs.epochal.com) for full documentation, and [`examples/`](https://github.com/epochal-org/epochal/tree/main/python/sandbox/examples) for local port forwarding and running coding agents inside a sandbox.

## License

Apache-2.0
