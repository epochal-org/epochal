"""The types of web search and fetch, the same for both ways the API serves the web: the live web,
:class:`~epochal.api.live.Live` from :meth:`epochal.api.Client.live`, and the web held to a past
instant, :class:`~epochal.api.time_portal.TimePortal` from :meth:`epochal.api.Client.time_portal`.

    from epochal.api import Client
    from epochal.api.web import PageStatus

    with Client() as client:
        page = client.live().fetch("https://example.com/news", max_age=3600)
        print(page.content if page.status is PageStatus.SUCCESS else page.page_error)
"""

from epochal.api._types import (
    Category,
    Entity,
    FetchResponse,
    Location,
    PageError,
    PageStatus,
    SearchResponse,
    SearchResult,
)

__all__ = [
    "Category",
    "Entity",
    "FetchResponse",
    "Location",
    "PageError",
    "PageStatus",
    "SearchResponse",
    "SearchResult",
]
