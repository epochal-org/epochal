# epochal-api

Official Python client for the [Epochal](https://epochal.com) API.

For full guides, API reference, entities, sandboxes, and error handling, see [docs.epochal.com](https://docs.epochal.com) (especially the [SDK guide](https://docs.epochal.com/docs/clients/sdks)).

## Install

```sh
pip install epochal-api
export EPOCHAL_API_KEY=...
```

Requires Python 3.9+. Create an API key at [console.epochal.com/keys](https://console.epochal.com/keys). For higher-level sandbox helpers (command streaming, file transfer, port forwarding), install [`epochal-sandbox`](https://pypi.org/project/epochal-sandbox/).

## Quickstart

```python
from epochal.api import Client

with Client() as client:
    # Live web
    live = client.live().search("fed rate decision")
    print(live.results[0].url)

    # Time Portal (web as of 2025-03-12)
    portal = client.time_portal("2025-03-12")
    found = portal.search("fed rate decision")
    page = portal.fetch("https://example.com/news")
    print(found.results[0].url, page.title)
```

`AsyncClient` provides the same API for `asyncio`.

See [docs.epochal.com](https://docs.epochal.com) for everything else: search and fetch options, Time Portal sandboxes, typed World entities, retries, and configuration.

## License

Apache-2.0
