"""Live search and fetch, and the time portal taking the same calls less the live-only options."""

from __future__ import annotations

import datetime as dt
from collections.abc import Callable
from typing import Any

import httpx
import pytest
from epochal.api import DecodeError, InvalidArgumentError
from epochal.api.web import Location, PageStatus
from fake_api import Api, Fake, body

SEARCH = {
    "request_id": "7c2e5f0a",
    "results": [
        {
            "title": "Battery plant start pushed back to late 2027",
            "url": "https://news.example.com/energy/battery-plant-delay",
            "snippet": "The cell maker said commissioning would slip by three quarters…",
            "published_at": "2026-08-19T06:12:00Z",
            "domain": "example.com",
            "language": "en",
            "entity": None,
        }
    ],
    "entities": [],
}
FETCH = {
    "request_id": "7c2e5f0a",
    "status": "success",
    "id": "6b81feebde1a4821a125fb307894e7ad",
    "url": "https://news.example.com/energy/battery-plant-delay",
    "final_url": "https://news.example.com/energy/battery-plant-delay/",
    "title": "Battery plant start pushed back to late 2027",
    "description": None,
    "author": "Jane Doe",
    "published_at": "2026-08-19T06:12:00Z",
    "language": "en",
    "content": "# Battery plant start pushed back to late 2027",
    "truncated": False,
    "entity": None,
}


def route(request: httpx.Request) -> httpx.Response:
    if request.url.path.endswith("/search"):
        return httpx.Response(200, json=SEARCH)
    if request.url.path.endswith("/fetch"):
        return httpx.Response(200, json=FETCH)
    return httpx.Response(404)


MakeApi = Callable[..., Api]


def test_live_search_holds_to_no_instant_and_sends_its_own_fields(make_api: MakeApi) -> None:
    fake = Fake(route)
    found = make_api(fake).live.search(
        "european battery gigafactory delays",
        location="DE",
        published_after=dt.date(2026, 1, 1),
        published_before=dt.datetime(2026, 9, 1, 21, tzinfo=dt.timezone(dt.timedelta(hours=9))),
    )

    seen = fake.last
    assert str(seen.url) == "https://api.test/v1/search"
    assert "accept-datetime" not in seen.headers
    assert body(seen) == {
        "query": "european battery gigafactory delays",
        "location": "DE",
        "published_after": "2026-01-01T00:00:00Z",
        "published_before": "2026-09-01T12:00:00Z",
    }
    assert found.as_of is None
    assert found.request_id == "7c2e5f0a"
    assert found.results[0].published_at == dt.datetime(2026, 8, 19, 6, 12, tzinfo=dt.timezone.utc)


def test_a_point_location_goes_out_as_coordinates(make_api: MakeApi) -> None:
    fake = Fake(route)
    make_api(fake).live.search("q", location=Location(52.52, 13.405, country="DE"))

    assert body(fake.last)["location"] == {"latitude": 52.52, "longitude": 13.405, "country": "DE"}


@pytest.mark.parametrize(
    ("max_age", "header"),
    [(0, "max-age=0"), (dt.timedelta(days=1), "max-age=86400"), (None, None)],
)
def test_live_fetch_asks_for_a_copy_no_older_than_max_age(
    make_api: MakeApi, max_age: int | dt.timedelta | None, header: str | None
) -> None:
    fake = Fake(route)
    page = make_api(fake).live.fetch(
        "https://news.example.com/energy/battery-plant-delay", max_characters=2000, max_age=max_age
    )

    seen = fake.last
    assert str(seen.url) == "https://api.test/v1/fetch"
    assert "accept-datetime" not in seen.headers
    assert seen.headers.get("cache-control") == header
    assert body(seen) == {
        "url": "https://news.example.com/energy/battery-plant-delay",
        "max_characters": 2000,
    }
    assert page.as_of is None
    assert page.status is PageStatus.SUCCESS
    assert page.author == "Jane Doe"


@pytest.mark.parametrize("max_age", [-1, dt.timedelta(seconds=1.5), 1.5])
def test_a_max_age_not_in_whole_seconds_is_refused_before_sending(
    make_api: MakeApi, max_age: object
) -> None:
    fake = Fake(route)
    with pytest.raises(InvalidArgumentError):
        make_api(fake).live.fetch("https://example.com/", max_age=max_age)
    assert fake.seen == []


def test_a_live_call_is_billed_so_retried_only_when_not_processed(make_api: MakeApi) -> None:
    fake = Fake(route, queue=[httpx.Response(503), httpx.Response(502)])
    with pytest.raises(Exception, match="502"):
        make_api(fake).live.search("q")
    assert len(fake.seen) == 2


@pytest.mark.parametrize(
    ("call", "option"),
    [
        ("search", {"location": "US"}),
        ("search", {"published_before": "2025-01-01"}),
        ("fetch", {"max_age": 0}),
    ],
)
def test_the_time_portal_takes_no_live_only_option(
    make_api: MakeApi, call: str, option: dict[str, object]
) -> None:
    fake = Fake(route)
    with pytest.raises(TypeError):
        getattr(make_api(fake), call)("https://example.com/", **option)
    assert fake.seen == []


def test_the_time_portal_answers_with_the_live_types_and_its_instant(make_api: MakeApi) -> None:
    fake = Fake(lambda r: httpx.Response(200, json={"as_of": "2026-03-01T00:00:00Z", **SEARCH}))
    api = make_api(fake)
    held, live = api.search("q"), api.live.search("q")

    assert type(held) is type(live)
    assert held.as_of == dt.datetime(2026, 3, 1, tzinfo=dt.timezone.utc)
    assert held.results == live.results


@pytest.mark.parametrize("call", ["search", "fetch"])
def test_a_live_answer_on_a_time_portal_route_is_not_the_portals(
    make_api: MakeApi, call: str
) -> None:
    fake = Fake(route)
    api = make_api(fake)

    getattr(api.live, call)("https://example.com/")
    with pytest.raises(DecodeError):
        getattr(api, call)("https://example.com/")
    assert len(fake.seen) == 2


def first_url(web: Any) -> tuple[dt.datetime | None, str]:
    """Searches whichever web it is given, as code written once for both would."""
    return web.as_of, web.search("q").results[0].url


def test_code_written_once_takes_either_handle(make_api: MakeApi) -> None:
    held_answer = {"as_of": "2026-03-01T23:59:59Z", **SEARCH}
    fake = Fake(
        lambda r: httpx.Response(200, json=held_answer if "time-portal" in r.url.path else SEARCH)
    )
    api = make_api(fake, as_of="2026-03-01")

    live, held = first_url(api.live), first_url(api)

    assert live == (None, held[1])
    assert held[0] == dt.datetime(2026, 3, 1, 23, 59, 59, tzinfo=dt.timezone.utc)
    assert [r.url.path for r in fake.seen] == ["/v1/search", "/v1/time-portal/search"]


@pytest.mark.parametrize("name", ["domains", "exclude_domains", "languages", "categories"])
def test_a_bare_str_for_a_list_is_refused_live_and_held(make_api: MakeApi, name: str) -> None:
    fake = Fake(route)
    api = make_api(fake)
    for web in (api.live, api):
        with pytest.raises(InvalidArgumentError, match=name):
            web.search("q", **{name: "reuters.com"})
    assert fake.seen == []
