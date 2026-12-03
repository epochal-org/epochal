"""The live web: search and fetch as the web is now. Its calls are methods of :class:`Live`, from
:meth:`epochal.api.Client.live` (:class:`AsyncLive` from :meth:`epochal.api.AsyncClient.live`);
they take and return the types in :mod:`epochal.api.web`.

    from epochal.api import Client

    with Client() as client:
        for hit in client.live().search("fed rate decision", location="US").results:
            print(hit.title, hit.url, hit.published_at)
"""

from epochal.api._async_client import AsyncLive
from epochal.api._client import Live

__all__ = ["AsyncLive", "Live"]
