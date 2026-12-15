"""Fields added after release default to ``None`` and come last, so earlier calls still work."""

from __future__ import annotations

import dataclasses
import datetime as dt

import pytest
from epochal.api import entities

LATE = {
    "CryptoPriceHistory": ["interval"],
    "StockPriceHistory": ["interval"],
    "WeatherProperties": ["days_interval"],
    "CryptoDailyBar": ["end_date", "n_days", "partial"],
    "DailyBar": ["end_date", "n_days", "partial"],
    "WeatherDay": ["end_date", "n_days", "partial"],
}


@pytest.mark.parametrize("model", LATE)
def test_positional_call_without_the_late_fields_still_works(model: str) -> None:
    cls = getattr(entities, model)
    fields = dataclasses.fields(cls)
    required = [f for f in fields if f.default is dataclasses.MISSING]
    assert [f.name for f in fields[len(required) :]] == LATE[model]
    built = cls(*[None] * len(required))
    assert all(getattr(built, name) is None for name in LATE[model])


def test_earlier_crypto_history_signature() -> None:
    start, end = dt.date(2026, 11, 1), dt.date(2026, 11, 2)
    history = entities.CryptoPriceHistory(start, end, [])
    assert (history.from_, history.to, history.bars, history.interval) == (start, end, [], None)
    bar = entities.CryptoDailyBar(
        dt.date(2026, 11, 1), 1.0, 2.0, 0.5, 1.5, 3.0, entities.Currency("USDT")
    )
    assert (bar.end_date, bar.n_days, bar.partial) == (None, None, None)
