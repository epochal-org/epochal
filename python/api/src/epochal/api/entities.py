"""The typed layout of each public entity type's ``properties``, from
:attr:`epochal.api.web.Entity.typed`. Every enum is open: a value this version
doesn't name reads as the ``str`` sent.

Generated from spec/entities.json by python/scripts/entities.py; edit that script, then run it.
"""

from __future__ import annotations

import datetime as dt
import enum
import math
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any, Self, TypeAlias, TypeVar

from epochal.api import _wire
from epochal.api._errors import DecodeError

_T = TypeVar("_T")


def _opt(parse: Callable[[Any], _T], value: Any) -> _T | None:
    return None if value is None else parse(value)


def _list(parse: Callable[[Any], _T], values: Any) -> list[_T]:
    if not isinstance(values, list):
        raise TypeError(f"expected a list, got {values!r}")
    return [parse(v) for v in values]


def _str(value: Any) -> str:
    if not isinstance(value, str):
        raise TypeError(f"expected a string, got {value!r}")
    return value


def _int(value: Any) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise TypeError(f"expected an integer, got {value!r}")
    return value


def _uint(value: Any) -> int:
    if not 0 <= _int(value) < 2**64:
        raise ValueError(f"expected an integer in u64 range, got {value!r}")
    return int(value)


def _float(value: Any) -> float:
    if isinstance(value, bool) or not isinstance(value, int | float):
        raise TypeError(f"expected a number, got {value!r}")
    if not math.isfinite(value):
        raise ValueError(f"expected a finite number, got {value!r}")
    return float(value)


def _bool(value: Any) -> bool:
    if not isinstance(value, bool):
        raise TypeError(f"expected a boolean, got {value!r}")
    return value


class _Open(enum.StrEnum):
    """An enum whose values a newer server may add; those read as the ``str`` sent."""

    @classmethod
    def read(cls, value: Any) -> Self | str:
        text = _str(value)
        try:
            return cls(text)
        except ValueError:
            return text


@dataclass(frozen=True, slots=True)
class Address:
    """A postal address. Any part may be `null`."""

    formatted: str | None
    """The whole address on one line."""
    street: str | None
    """Street and number."""
    city: str | None
    """City or town."""
    region: str | None
    """State, province, or equivalent."""
    postal_code: str | None
    """Postal code."""
    country_code: str | None
    """ISO 3166-1 alpha-2 country code."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Address:
        return cls(
            formatted=_opt(_str, j.get("formatted")),
            street=_opt(_str, j.get("street")),
            city=_opt(_str, j.get("city")),
            region=_opt(_str, j.get("region")),
            postal_code=_opt(_str, j.get("postal_code")),
            country_code=_opt(_str, j.get("country_code")),
        )


@dataclass(frozen=True, slots=True)
class Condition:
    """A WMO weather code and its label."""

    code: int
    """The WMO weather code (code table 4677, 0–99)."""
    label: str
    """The code in words, such as `Partly cloudy`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Condition:
        return cls(
            code=_uint(j["code"]),
            label=_str(j["label"]),
        )


@dataclass(frozen=True, slots=True)
class CryptoDailyBar:
    """One row of a crypto price history, in its `currency`: a UTC day's prices, or a week's or
    month's when the history's `interval` says so."""

    date: dt.date
    """The UTC day, or the first UTC day of a weekly or monthly row."""
    open: float
    """The first price of the row."""
    high: float
    """The highest price in the row."""
    low: float
    """The lowest price in the row."""
    close: float
    """The last price of the row."""
    volume: float
    """The coin traded in the row, in coin units to two decimals."""
    currency: Currency | str
    """The currency of the row's prices."""
    end_date: dt.date | None = None
    """The last UTC day with data in the row; `date` is the first. `null` on a daily row."""
    n_days: int | None = None
    """The number of UTC days with data in the row. `null` on a daily row."""
    partial: bool | None = None
    """Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    the instant. `null` on a daily row."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoDailyBar:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
            volume=_float(j["volume"]),
            currency=Currency.read(j["currency"]),
            end_date=_opt(dt.date.fromisoformat, j.get("end_date")),
            n_days=_opt(_uint, j.get("n_days")),
            partial=_opt(_bool, j.get("partial")),
        )


@dataclass(frozen=True, slots=True)
class CryptoDay:
    """One UTC day of trading, rolled up from 1-minute bars."""

    date: dt.date
    """The UTC day."""
    open: float
    """The price at the start of the day's first bar."""
    high: float
    """The highest price."""
    low: float
    """The lowest price."""
    close: float
    """The price at the end of the day's last bar, or the last price while `partial` is true."""
    volume: float
    """The coin traded, in coin units to two decimals."""
    quote_volume: float | None
    """The value traded in `currency`, to two decimals. `null` when the market does not publish it."""
    trades: int | None
    """The number of trades. `null` when the market does not publish it."""
    currency: Currency | str
    """The currency of the day's prices."""
    previous_close: float | None
    """The previous UTC day's close. `null` without a previous day."""
    change: float | None
    """`close` minus `previous_close`. `null` without a previous day."""
    change_pct: float | None
    """`change` as a percentage of `previous_close`. `null` without a previous day."""
    partial: bool
    """Whether the day's last bar is not yet published at the instant."""
    through: dt.datetime
    """The start of the last minute the day includes."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoDay:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
            volume=_float(j["volume"]),
            quote_volume=_opt(_float, j.get("quote_volume")),
            trades=_opt(_uint, j.get("trades")),
            currency=Currency.read(j["currency"]),
            previous_close=_opt(_float, j.get("previous_close")),
            change=_opt(_float, j.get("change")),
            change_pct=_opt(_float, j.get("change_pct")),
            partial=_bool(j["partial"]),
            through=_wire.parse_instant(j["through"]),
        )


@dataclass(frozen=True, slots=True)
class CryptoPriceHistory:
    """Price rows, one per UTC day with data, or per calendar week or month with data when
    `interval` says so. The last row is cut short when the range reaches the instant."""

    from_: dt.date
    """The first date asked for, inclusive."""
    to: dt.date
    """The last date asked for, inclusive, clipped to the instant."""
    bars: list[CryptoDailyBar]
    """One row per `interval` with data, oldest first."""
    interval: SeriesInterval | str | None = None
    """The span of each row of `bars`: a UTC day (`1d`), a calendar week (`1w`) or a calendar
    month (`1mo`). A range longer than 31 days can return weekly or monthly rows. `null` means
    `1d`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoPriceHistory:
        return cls(
            from_=dt.date.fromisoformat(j["from"]),
            to=dt.date.fromisoformat(j["to"]),
            interval=_opt(SeriesInterval.read, j.get("interval")),
            bars=_list(CryptoDailyBar.from_json, j.get("bars", [])),
        )


@dataclass(frozen=True, slots=True)
class CryptoPriceOnDate:
    """The UTC day of the requested `date`, clipped to the instant."""

    requested_date: dt.date
    """The URL's `date`, or the day containing the instant when `date` is later than it."""
    date: dt.date
    """The UTC day returned, the same as `requested_date`."""
    open: float
    """The price at the start of the day's first bar."""
    high: float
    """The highest price."""
    low: float
    """The lowest price."""
    close: float
    """The price at the end of the day's last bar, or the last price while `partial` is true."""
    volume: float
    """The coin traded, in coin units to two decimals."""
    quote_volume: float | None
    """The value traded in `currency`, to two decimals. `null` when the market does not publish it."""
    trades: int | None
    """The number of trades. `null` when the market does not publish it."""
    currency: Currency | str
    """The currency of the day's prices."""
    previous_close: float | None
    """The previous UTC day's close. `null` without a previous day."""
    change: float | None
    """`close` minus `previous_close`. `null` without a previous day."""
    change_pct: float | None
    """`change` as a percentage of `previous_close`. `null` without a previous day."""
    partial: bool
    """Whether the day's last bar is not yet published at the instant."""
    through: dt.datetime
    """The start of the last minute the day includes."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoPriceOnDate:
        return cls(
            requested_date=dt.date.fromisoformat(j["requested_date"]),
            date=dt.date.fromisoformat(j["date"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
            volume=_float(j["volume"]),
            quote_volume=_opt(_float, j.get("quote_volume")),
            trades=_opt(_uint, j.get("trades")),
            currency=Currency.read(j["currency"]),
            previous_close=_opt(_float, j.get("previous_close")),
            change=_opt(_float, j.get("change")),
            change_pct=_opt(_float, j.get("change_pct")),
            partial=_bool(j["partial"]),
            through=_wire.parse_instant(j["through"]),
        )


@dataclass(frozen=True, slots=True)
class CryptoProperties:
    """The properties of a crypto asset, which is one coin, not a trading pair. They hold its latest
    UTC day, the price at a minute, and the price on a date or the daily history that the URL asks
    for. Each day is rolled up from 1-minute bars of the best market Epochal holds for that day."""

    name: str
    """The asset's name, such as `Bitcoin`."""
    symbol: str
    """The asset's symbol at the instant, such as `BTC`."""
    currency: Currency | str
    """The currency of `latest` and `range_52w`, such as `USDT`. Every other priced object names
    its own currency, and `chart` is in the currency of `quote`."""
    stale_hours: int | None
    """Hours since the last trade (`latest.through`), rounded up, when that trade is more than 24
    hours before the instant. The price is then not current. `null` otherwise."""
    latest: CryptoDay | None
    """The UTC day that contains the instant, up to the instant. `null` when no price is visible."""
    range_52w: PriceRange | None
    """The low and high of the 365 UTC days to `latest.date`, in `currency`. `null` without `latest`."""
    quote: CryptoQuote | None
    """The price at the URL's `at`, or at the latest minute when the URL has no `at`."""
    chart: PriceChart | None
    """The price every hour over the 24 hours to `quote.at`, in the currency of `quote`. `null`
    when no minute in those hours is visible."""
    price_on_date: CryptoPriceOnDate | None
    """The UTC day of the URL's `date`, clipped to the instant. `null` without `date`."""
    price_history: CryptoPriceHistory | None
    """Price rows for the URL's `from` and `to`, daily or bucketed by `interval`. `null` without
    `from`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoProperties:
        return cls(
            name=_str(j["name"]),
            symbol=_str(j["symbol"]),
            currency=Currency.read(j["currency"]),
            stale_hours=_opt(_uint, j.get("stale_hours")),
            latest=_opt(CryptoDay.from_json, j.get("latest")),
            range_52w=_opt(PriceRange.from_json, j.get("range_52w")),
            quote=_opt(CryptoQuote.from_json, j.get("quote")),
            chart=_opt(PriceChart.from_json, j.get("chart")),
            price_on_date=_opt(CryptoPriceOnDate.from_json, j.get("price_on_date")),
            price_history=_opt(CryptoPriceHistory.from_json, j.get("price_history")),
        )


@dataclass(frozen=True, slots=True)
class CryptoQuote:
    """The price at one minute."""

    at: dt.datetime
    """The start of the minute. This is the URL's `at` rounded down to the minute, or
    `latest.through` when the URL has no `at`."""
    price: float
    """The price at the end of the minute."""
    currency: Currency | str
    """The currency of `price`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> CryptoQuote:
        return cls(
            at=_wire.parse_instant(j["at"]),
            price=_float(j["price"]),
            currency=Currency.read(j["currency"]),
        )


class Currency(_Open):
    """A currency: an ISO 4217 code, or a crypto quote asset such as `USDT`."""

    USD = "USD"
    USDT = "USDT"
    EUR = "EUR"
    GBP = "GBP"
    JPY = "JPY"
    CNY = "CNY"
    CHF = "CHF"
    CAD = "CAD"
    AUD = "AUD"
    NZD = "NZD"
    HKD = "HKD"
    SGD = "SGD"
    KRW = "KRW"
    INR = "INR"
    BRL = "BRL"
    MXN = "MXN"
    ZAR = "ZAR"
    SEK = "SEK"
    NOK = "NOK"
    DKK = "DKK"
    PLN = "PLN"
    CZK = "CZK"
    HUF = "HUF"
    RON = "RON"
    TRY = "TRY"
    ILS = "ILS"
    IDR = "IDR"
    MYR = "MYR"
    PHP = "PHP"
    THB = "THB"
    TWD = "TWD"
    LKR = "LKR"
    ISK = "ISK"


@dataclass(frozen=True, slots=True)
class DailyBar:
    """One row of a price history: a day's prices, or a week's or month's when the history's
    `interval` says so."""

    date: dt.date
    """The day, or the first day of the row's sessions in a weekly or monthly row."""
    open: float
    """The first price of the row."""
    high: float
    """The highest price in the row."""
    low: float
    """The lowest price in the row."""
    close: float
    """The last price of the row."""
    volume: int | None
    """Units traded in the row. `null` when it is not available."""
    end_date: dt.date | None = None
    """The last day of the row's sessions; `date` is the first. `null` on a daily row."""
    n_days: int | None = None
    """The number of sessions with data in the row. `null` on a daily row."""
    partial: bool | None = None
    """Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    the time asked. `null` on a daily row."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> DailyBar:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
            volume=_opt(_uint, j.get("volume")),
            end_date=_opt(dt.date.fromisoformat, j.get("end_date")),
            n_days=_opt(_uint, j.get("n_days")),
            partial=_opt(_bool, j.get("partial")),
        )


@dataclass(frozen=True, slots=True)
class Education:
    """A period of study."""

    school: EntityRef | None
    """The school. `null` when unnamed."""
    degree: str | None
    """The degree earned, as written, such as `MSEE`. `null` when unknown."""
    field_of_study: str | None
    """The field of study, as written. `null` when unknown."""
    start_date: PartialDate | None
    """When the study started. `null` when unknown."""
    end_date: PartialDate | None
    """When the study ended. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Education:
        return cls(
            school=_opt(EntityRef.from_json, j.get("school")),
            degree=_opt(_str, j.get("degree")),
            field_of_study=_opt(_str, j.get("field_of_study")),
            start_date=_opt(_str, j.get("start_date")),
            end_date=_opt(_str, j.get("end_date")),
        )


@dataclass(frozen=True, slots=True)
class EntityRef:
    """A reference to another entity or page."""

    id: str | None
    """The entity's URL, such as `https://world.epochal.com/organization/<id>`, or the URL of a
    page of one. `null` when the reference has no link, even if the entity has a page."""
    name: str
    """The name at the instant."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> EntityRef:
        return cls(
            id=_opt(_str, j.get("id")),
            name=_str(j["name"]),
        )


@dataclass(frozen=True, slots=True)
class Experience:
    """A position a person holds or held."""

    title: str | None
    """The job title. `null` when unknown."""
    organization: EntityRef | None
    """The employer. `null` when unnamed."""
    start_date: PartialDate | None
    """When the position started. `null` when unknown."""
    end_date: PartialDate | None
    """When the position ended. `null` when ongoing or unknown."""
    is_current: bool | None
    """Whether the person holds the position now. `null` when unknown."""
    location: str | None
    """Where the position is based, as written. `null` when unknown."""
    description: str | None
    """What the role involved, in the person's words. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Experience:
        return cls(
            title=_opt(_str, j.get("title")),
            organization=_opt(EntityRef.from_json, j.get("organization")),
            start_date=_opt(_str, j.get("start_date")),
            end_date=_opt(_str, j.get("end_date")),
            is_current=_opt(_bool, j.get("is_current")),
            location=_opt(_str, j.get("location")),
            description=_opt(_str, j.get("description")),
        )


@dataclass(frozen=True, slots=True)
class FundingRound:
    """A funding round."""

    round_type: FundingRoundType | str | None
    """The kind of round. `null` when unknown."""
    announced_on: dt.date | None
    """The day the round was announced. `null` when unknown."""
    amount: float | None
    """The amount raised, in `currency`. `null` when undisclosed."""
    currency: Currency | str | None
    """The currency of `amount`. `null` exactly when `amount` is `null`."""
    investors: list[EntityRef]
    """The investors named for the round, in source order."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> FundingRound:
        return cls(
            round_type=_opt(FundingRoundType.read, j.get("round_type")),
            announced_on=_opt(dt.date.fromisoformat, j.get("announced_on")),
            amount=_opt(_float, j.get("amount")),
            currency=_opt(Currency.read, j.get("currency")),
            investors=_list(EntityRef.from_json, j.get("investors", [])),
        )


class FundingRoundType(_Open):
    """The kind of a funding round, from the source's funding types."""

    PRE_SEED = "pre_seed"
    SEED = "seed"
    ANGEL = "angel"
    SERIES_A = "series_a"
    SERIES_B = "series_b"
    SERIES_C = "series_c"
    SERIES_D = "series_d"
    SERIES_E = "series_e"
    SERIES_F = "series_f"
    SERIES_G = "series_g"
    SERIES_H = "series_h"
    SERIES_I = "series_i"
    SERIES_J = "series_j"
    SERIES_UNKNOWN = "series_unknown"
    GRANT = "grant"
    DEBT_FINANCING = "debt_financing"
    CONVERTIBLE_NOTE = "convertible_note"
    EQUITY_CROWDFUNDING = "equity_crowdfunding"
    PRODUCT_CROWDFUNDING = "product_crowdfunding"
    PRIVATE_EQUITY = "private_equity"
    CORPORATE_ROUND = "corporate_round"
    POST_IPO_EQUITY = "post_ipo_equity"
    POST_IPO_DEBT = "post_ipo_debt"
    POST_IPO_SECONDARY = "post_ipo_secondary"
    SECONDARY_MARKET = "secondary_market"
    NON_EQUITY_ASSISTANCE = "non_equity_assistance"
    INITIAL_COIN_OFFERING = "initial_coin_offering"
    UNDISCLOSED = "undisclosed"


@dataclass(frozen=True, slots=True)
class GeoPoint:
    """A point on Earth."""

    lat: float
    """Latitude in degrees, north positive."""
    lon: float
    """Longitude in degrees, east positive."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> GeoPoint:
        return cls(
            lat=_float(j["lat"]),
            lon=_float(j["lon"]),
        )


@dataclass(frozen=True, slots=True)
class IntradayBar:
    """The prices of a span that starts at an instant, such as five minutes."""

    time: dt.datetime
    """The start of the span."""
    open: float
    """The first price."""
    high: float
    """The highest price."""
    low: float
    """The lowest price."""
    close: float
    """The last price."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> IntradayBar:
        return cls(
            time=_wire.parse_instant(j["time"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
        )


class LanguageProficiency(_Open):
    """How well a person speaks a language, from the profile's five levels."""

    ELEMENTARY = "elementary"
    LIMITED_WORKING = "limited_working"
    PROFESSIONAL_WORKING = "professional_working"
    FULL_PROFESSIONAL = "full_professional"
    NATIVE_OR_BILINGUAL = "native_or_bilingual"


@dataclass(frozen=True, slots=True)
class OfferingDateFact:
    """A date fact of an offering, with when it became public."""

    value: dt.date
    """The date."""
    public_at: dt.datetime
    """When this fact became public; for a fact from a filing, this is the filing's `public_at`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OfferingDateFact:
        return cls(
            value=dt.date.fromisoformat(j["value"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


@dataclass(frozen=True, slots=True)
class OfferingPriceFact:
    """A price per share, with when it became public."""

    value: float
    """The price."""
    currency: str
    """The currency, such as `USD`."""
    public_at: dt.datetime
    """When this fact became public; for a fact from a filing, this is the filing's `public_at`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OfferingPriceFact:
        return cls(
            value=_float(j["value"]),
            currency=_str(j["currency"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


@dataclass(frozen=True, slots=True)
class OfferingRangeFact:
    """A price range per share, with when it became public."""

    low: float
    """The low end."""
    high: float
    """The high end."""
    currency: str
    """The currency, such as `USD`."""
    public_at: dt.datetime
    """When this fact became public; for a fact from a filing, this is the filing's `public_at`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OfferingRangeFact:
        return cls(
            low=_float(j["low"]),
            high=_float(j["high"]),
            currency=_str(j["currency"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


class OfferingStatus(_Open):
    """Where an offering stands.

    - `filed`: The registration statement is public.
    - `range_set`: A price range is public.
    - `priced`: The offer price is public.
    - `postponed`: The listing was put off.
    - `withdrawn`: The registration was withdrawn."""

    FILED = "filed"
    RANGE_SET = "range_set"
    PRICED = "priced"
    POSTPONED = "postponed"
    WITHDRAWN = "withdrawn"


@dataclass(frozen=True, slots=True)
class OfferingStatusFact:
    """An offering's status, with when it became public."""

    value: OfferingStatus | str
    """The status."""
    public_at: dt.datetime
    """When this fact became public; for a fact from a filing, this is the filing's `public_at`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OfferingStatusFact:
        return cls(
            value=OfferingStatus.read(j["value"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


@dataclass(frozen=True, slots=True)
class OfferingTextFact:
    """A text fact of an offering, with when it became public."""

    value: str
    """The value."""
    public_at: dt.datetime
    """When this fact became public; for a fact from a filing, this is the filing's `public_at`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OfferingTextFact:
        return cls(
            value=_str(j["value"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


@dataclass(frozen=True, slots=True)
class OrganizationProperties:
    """The properties of a company."""

    name: str
    """The company's common name, such as `NVIDIA`."""
    legal_name: str | None
    """The company's full legal name, such as `NVIDIA Corporation`. `null` when unknown."""
    description: str | None
    """What the company does, in its own words, as plain text. `null` when unknown."""
    tagline: str | None
    """The company's one-line headline, in its own words. `null` when unknown."""
    domain: str | None
    """The website's host without scheme or path, such as `nvidia.com`. `null` when unknown."""
    industry: str | None
    """The primary industry as the profile names it, such as `Computer Hardware Manufacturing`.
    `null` when unknown."""
    specialties: list[str]
    """The specialties the company lists, distinct, in profile order."""
    founded_year: int | None
    """The year it was founded. `null` when unknown."""
    employee_count: int | None
    """The number of employees on the profile. `null` when unknown."""
    headquarters: Address | None
    """Where the company is headquartered. `null` when no part is known."""
    revenue_range: RevenueRange | None
    """The annual revenue band. `null` when unknown."""
    ticker: str | None
    """The stock ticker of the listing, such as `NVDA`. `null` when not listed or unknown."""
    exchange: str | None
    """The listing's exchange code as the profile writes it, such as `NASDAQ`. `null` when unknown."""
    latest_funding_round: FundingRound | None
    """The same round as `funding_rounds[0]`. `null` when `funding_rounds` is empty."""
    funding_rounds: list[FundingRound]
    """Dated rounds announced on or before `updated_at`, newest first, without exact duplicates."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> OrganizationProperties:
        return cls(
            name=_str(j["name"]),
            legal_name=_opt(_str, j.get("legal_name")),
            description=_opt(_str, j.get("description")),
            tagline=_opt(_str, j.get("tagline")),
            domain=_opt(_str, j.get("domain")),
            industry=_opt(_str, j.get("industry")),
            specialties=_list(_str, j.get("specialties", [])),
            founded_year=_opt(_uint, j.get("founded_year")),
            employee_count=_opt(_uint, j.get("employee_count")),
            headquarters=_opt(Address.from_json, j.get("headquarters")),
            revenue_range=_opt(RevenueRange.from_json, j.get("revenue_range")),
            ticker=_opt(_str, j.get("ticker")),
            exchange=_opt(_str, j.get("exchange")),
            latest_funding_round=_opt(FundingRound.from_json, j.get("latest_funding_round")),
            funding_rounds=_list(FundingRound.from_json, j.get("funding_rounds", [])),
        )


PartialDate: TypeAlias = str
"""A date to the precision the source states: `1993`, `1993-04`, or `1993-04-05`."""


@dataclass(frozen=True, slots=True)
class PersonLanguage:
    """A language a person speaks."""

    name: str
    """The language, such as `Spanish`."""
    proficiency: LanguageProficiency | str | None
    """How well the person knows the language. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PersonLanguage:
        return cls(
            name=_str(j["name"]),
            proficiency=_opt(LanguageProficiency.read, j.get("proficiency")),
        )


@dataclass(frozen=True, slots=True)
class PersonLocation:
    """Where a person is based."""

    formatted: str | None
    """The place as one line, such as `Austin, Texas, United States`. `null` when unknown."""
    country_code: str | None
    """ISO 3166-1 alpha-2 country code, uppercase. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PersonLocation:
        return cls(
            formatted=_opt(_str, j.get("formatted")),
            country_code=_opt(_str, j.get("country_code")),
        )


@dataclass(frozen=True, slots=True)
class PersonPost:
    """A post the person published."""

    text: str
    """The post's text, or the text it reposts when it adds none."""
    posted_on: dt.date
    """The day it was posted."""
    like_count: int | None
    """The number of likes. `null` when unknown."""
    comment_count: int | None
    """The number of comments. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PersonPost:
        return cls(
            text=_str(j["text"]),
            posted_on=dt.date.fromisoformat(j["posted_on"]),
            like_count=_opt(_uint, j.get("like_count")),
            comment_count=_opt(_uint, j.get("comment_count")),
        )


@dataclass(frozen=True, slots=True)
class PersonProperties:
    """The properties of a person."""

    name: str
    """The person's full name."""
    headline: str | None
    """A one-line professional summary. `null` when unknown."""
    summary: str | None
    """The person's own description of themselves. `null` when unknown."""
    industry: str | None
    """The industry as the profile names it. `null` when unknown."""
    location: PersonLocation | None
    """Where the person is based. `null` when both parts are unknown."""
    follower_count: int | None
    """The number of followers of the professional profile. `null` when unknown."""
    experience: list[Experience]
    """Positions, current ones first, then the most recent end or start date first."""
    education: list[Education]
    """Periods of study, most recent first."""
    skills: list[str]
    """The skills the person lists, distinct, in profile order."""
    languages: list[PersonLanguage]
    """Languages the person speaks, distinct by name."""
    posts: list[PersonPost]
    """Recent posts dated on or before `updated_at`, newest first."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PersonProperties:
        return cls(
            name=_str(j["name"]),
            headline=_opt(_str, j.get("headline")),
            summary=_opt(_str, j.get("summary")),
            industry=_opt(_str, j.get("industry")),
            location=_opt(PersonLocation.from_json, j.get("location")),
            follower_count=_opt(_uint, j.get("follower_count")),
            experience=_list(Experience.from_json, j.get("experience", [])),
            education=_list(Education.from_json, j.get("education", [])),
            skills=_list(_str, j.get("skills", [])),
            languages=_list(PersonLanguage.from_json, j.get("languages", [])),
            posts=_list(PersonPost.from_json, j.get("posts", [])),
        )


@dataclass(frozen=True, slots=True)
class PlaceOpeningHours:
    """The hours a place is open on one weekday."""

    day: Weekday | str
    """The weekday."""
    hours: str
    """The hours as the map writes them, such as `9 am to 12 am`, or `Closed`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PlaceOpeningHours:
        return cls(
            day=Weekday.read(j["day"]),
            hours=_str(j["hours"]),
        )


@dataclass(frozen=True, slots=True)
class PlaceProperties:
    """The properties of a place, which is a business or point of interest, as of the instant."""

    name: str
    """The place's name."""
    category: str | None
    """The main category, as the map labels it, such as `Historical landmark`. It is normally
    `categories[0]`. `null` when unknown."""
    categories: list[str]
    """Every category, main one first."""
    description: str | None
    """What the place is, in a sentence or two. `null` when unknown."""
    summary: list[str]
    """A longer account of the place, one paragraph per entry."""
    address: Address | None
    """The street address. `null` when no part is known."""
    location: GeoPoint | None
    """The place's coordinates. `null` when unknown or out of range."""
    phone: str | None
    """The phone number, as the map lists it. `null` when unknown."""
    website: str | None
    """The place's own website, a full URL. `null` when unknown."""
    opening_hours: list[PlaceOpeningHours]
    """Opening hours per weekday, Monday first, in zero to seven rows."""
    rating: PlaceRating | None
    """A summary of the place's reviews. `null` when neither score nor count is known."""
    status: PlaceStatus
    """Whether the place is open."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PlaceProperties:
        return cls(
            name=_str(j["name"]),
            category=_opt(_str, j.get("category")),
            categories=_list(_str, j.get("categories", [])),
            description=_opt(_str, j.get("description")),
            summary=_list(_str, j.get("summary", [])),
            address=_opt(Address.from_json, j.get("address")),
            location=_opt(GeoPoint.from_json, j.get("location")),
            phone=_opt(_str, j.get("phone")),
            website=_opt(_str, j.get("website")),
            opening_hours=_list(PlaceOpeningHours.from_json, j.get("opening_hours", [])),
            rating=_opt(PlaceRating.from_json, j.get("rating")),
            status=PlaceStatus.from_json(j["status"]),
        )


@dataclass(frozen=True, slots=True)
class PlaceRating:
    """A summary of a place's reviews."""

    score: float | None
    """The average star rating, 1 to 5. `null` when unknown."""
    review_count: int | None
    """How many reviews the place has. `null` when unknown."""
    distribution: list[PlaceStarCount]
    """Reviews per star level, from 1 to 5, ascending. It has exactly five rows, or none when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PlaceRating:
        return cls(
            score=_opt(_float, j.get("score")),
            review_count=_opt(_uint, j.get("review_count")),
            distribution=_list(PlaceStarCount.from_json, j.get("distribution", [])),
        )


@dataclass(frozen=True, slots=True)
class PlaceStarCount:
    """How many reviews gave one star level."""

    stars: int
    """The star level, 1 to 5."""
    count: int
    """Reviews at that level."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PlaceStarCount:
        return cls(
            stars=_uint(j["stars"]),
            count=_uint(j["count"]),
        )


class PlaceState(_Open):
    """Whether a place is open.

    - `closed`: Permanently closed.
    - `removed`: Gone from the map."""

    OPEN = "open"
    TEMPORARILY_CLOSED = "temporarily_closed"
    CLOSED = "closed"
    REMOVED = "removed"


@dataclass(frozen=True, slots=True)
class PlaceStatus:
    """A place's state and, when it is not open, when the map first showed it."""

    state: PlaceState | str
    """Whether the place is open."""
    detected_at: dt.datetime | None
    """When the map first showed the current non-open state. `null` for an open place or when
    unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PlaceStatus:
        return cls(
            state=PlaceState.read(j["state"]),
            detected_at=_opt(_wire.parse_instant, j.get("detected_at")),
        )


@dataclass(frozen=True, slots=True)
class Precipitation:
    """Precipitation in both units."""

    mm: float
    """Millimeters."""
    inch: float
    """Inches."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Precipitation:
        return cls(
            mm=_float(j["mm"]),
            inch=_float(j["inch"]),
        )


class PriceBasis(_Open):
    """How prices are adjusted for corporate actions visible at the time asked.

    - `raw`: As traded.
    - `split_adjusted`: Adjusted for splits.
    - `adjusted`: Adjusted for splits and dividends."""

    RAW = "raw"
    SPLIT_ADJUSTED = "split_adjusted"
    ADJUSTED = "adjusted"


@dataclass(frozen=True, slots=True)
class PriceChart:
    """Prices, oldest first. The field that holds the chart says what span it covers and how often."""

    prices: list[PricePoint]
    """One price per step that has one, oldest first."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PriceChart:
        return cls(
            prices=_list(PricePoint.from_json, j.get("prices", [])),
        )


@dataclass(frozen=True, slots=True)
class PricePoint:
    """A price at a point in time."""

    time: dt.datetime
    """The time of the price."""
    price: float
    """The price."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PricePoint:
        return cls(
            time=_wire.parse_instant(j["time"]),
            price=_float(j["price"]),
        )


@dataclass(frozen=True, slots=True)
class PriceRange:
    """The lowest and highest price over a span."""

    low: float
    """The lowest low."""
    high: float
    """The highest high."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> PriceRange:
        return cls(
            low=_float(j["low"]),
            high=_float(j["high"]),
        )


@dataclass(frozen=True, slots=True)
class RevenueRange:
    """An annual revenue band, in US dollars per year."""

    min_usd: float
    """The band's lower bound. `0` for the lowest band."""
    max_usd: float | None
    """The band's upper bound. `null` for the open top band."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> RevenueRange:
        return cls(
            min_usd=_float(j["min_usd"]),
            max_usd=_opt(_float, j.get("max_usd")),
        )


class SecurityType(_Open):
    """The kind of security.

    - `common_stock`: Common stock.
    - `adr`: An American depositary receipt.
    - `preferred`: Preferred stock.
    - `etf`: An exchange-traded fund."""

    COMMON_STOCK = "common_stock"
    ADR = "adr"
    PREFERRED = "preferred"
    ETF = "etf"


class SeriesInterval(_Open):
    """The span one row of a range covers.

    - `1d`: One day, or one session for a stock.
    - `1w`: One calendar week, Monday to Sunday.
    - `1mo`: One calendar month."""

    DAY = "1d"
    WEEK = "1w"
    MONTH = "1mo"


class Sport(_Open):
    """A sport."""

    BASKETBALL = "basketball"
    FOOTBALL = "football"
    BASEBALL = "baseball"
    HOCKEY = "hockey"
    SOCCER = "soccer"
    AUSTRALIAN_FOOTBALL = "australian_football"
    RUGBY_LEAGUE = "rugby_league"
    LACROSSE = "lacrosse"
    TENNIS = "tennis"
    GOLF = "golf"
    MMA = "mma"
    RACING = "racing"


@dataclass(frozen=True, slots=True)
class SportsAthlete:
    """An athlete at the time asked."""

    name: str
    """The athlete's name."""
    team: EntityRef | None
    """The team the athlete is on. `null` when none is held, and in an individual sport."""
    position: str | None
    """The position, such as `G`. `null` when unknown."""
    jersey: str | None
    """The jersey number as written. `null` when unknown."""
    injury: SportsInjury | None
    """The athlete's injury note at the time asked. Left out when none."""
    seasons: list[SportsAthleteSeason]
    """The athlete's season lines held at the time asked, newest season first: one per stat group
    and team, split by team after a trade. Left out when none."""
    box_scores: SportsAthleteLines | None
    """The athlete's box-score lines in the `from`/`to` the URL asked for. `null` without them."""
    events: SportsGames | None
    """An individual sport's athlete's events in the `from`/`to` the URL asked for; without them,
    or when a range holding the day asked has none, its last three started by the time asked
    and its next scheduled one. `null` when it has none within a year, and in a team sport."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsAthlete:
        return cls(
            name=_str(j["name"]),
            team=_opt(EntityRef.from_json, j.get("team")),
            position=_opt(_str, j.get("position")),
            jersey=_opt(_str, j.get("jersey")),
            injury=_opt(SportsInjury.from_json, j.get("injury")),
            seasons=_list(SportsAthleteSeason.from_json, j.get("seasons", [])),
            box_scores=_opt(SportsAthleteLines.from_json, j.get("box_scores")),
            events=_opt(SportsGames.from_json, j.get("events")),
        )


@dataclass(frozen=True, slots=True)
class SportsAthleteLine:
    """One athlete's statistics in one game."""

    game_id: str
    """The game page's URL."""
    date: dt.date
    """The game's scoreboard date."""
    team: EntityRef
    """The team the athlete played for."""
    stats: list[SportsStat]
    """The line, as in the game's box score."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsAthleteLine:
        return cls(
            game_id=_str(j["game_id"]),
            date=dt.date.fromisoformat(j["date"]),
            team=EntityRef.from_json(j["team"]),
            stats=_list(SportsStat.from_json, j.get("stats", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsAthleteLines:
    """An athlete's box-score lines over a date range, oldest first."""

    lines: list[SportsAthleteLine]
    """The lines. Empty on a range the athlete did not play in."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsAthleteLines:
        return cls(
            lines=_list(SportsAthleteLine.from_json, j.get("lines", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsAthleteSeason:
    """One athlete's headline statistics for one season, stat group and team."""

    season: SportsSeason
    """The season."""
    team: EntityRef | None
    """The team the figures are for. `null` for the athlete's total over every team of the season."""
    group: str
    """The league's stat group, such as `averages`, `totals`, `passing` or `goaltender`."""
    stats: list[SportsStat]
    """The headline statistics of the group, as the league's season table lists them."""
    as_of: dt.date | None
    """The date these figures were published: a finished season's last game, or the latest update for the
    season in progress. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsAthleteSeason:
        return cls(
            season=SportsSeason.from_json(j["season"]),
            team=_opt(EntityRef.from_json, j.get("team")),
            group=_str(j["group"]),
            stats=_list(SportsStat.from_json, j.get("stats", [])),
            as_of=_opt(dt.date.fromisoformat, j.get("as_of")),
        )


@dataclass(frozen=True, slots=True)
class SportsBoxLine:
    """One athlete's statistics in a game."""

    team: EntityRef
    """The athlete's team."""
    athlete: EntityRef
    """The athlete."""
    group: SportsStatGroup | str | None
    """The statistics group. `null` when the sport has none."""
    stats: list[SportsStat]
    """The line. Empty for a player who did not play."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsBoxLine:
        return cls(
            team=EntityRef.from_json(j["team"]),
            athlete=EntityRef.from_json(j["athlete"]),
            group=_opt(SportsStatGroup.read, j.get("group")),
            stats=_list(SportsStat.from_json, j.get("stats", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsEntrant:
    """One athlete of an individual event."""

    athlete: EntityRef
    """The athlete; `id` is `null` for a doubles pair."""
    place: int | None
    """The finishing place once final: 1 for the winner; a race's classified position; a golfer's
    place, shared on a tie. `null` where the sport does not rank."""
    to_par: int | None
    """A golfer's score to par: `-25`, or `0` for even. `null` outside stroke play."""
    periods: list[float | None]
    """Each period's score: a tennis set's games, a golf round to par. `null` for a period not played."""
    winner: bool | None
    """Whether the athlete won. `null` until the event is final."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsEntrant:
        return cls(
            athlete=EntityRef.from_json(j["athlete"]),
            place=_opt(_uint, j.get("place")),
            to_par=_opt(_int, j.get("to_par")),
            periods=_list(lambda v: _opt(_float, v), j.get("periods", [])),
            winner=_opt(_bool, j.get("winner")),
        )


@dataclass(frozen=True, slots=True)
class SportsGame:
    """A game as it stood at the time asked."""

    id: str
    """The game's page URL, `https://world.epochal.com/sports/<league>/games/<game>`."""
    date: dt.date
    """The scoreboard date."""
    season_type: SportsSeasonType | str | None
    """Whether the game is in the preseason, the regular season or the postseason. `null` for a
    league that does not have one, such as soccer."""
    start: dt.datetime | None
    """When the game starts. `null` when the time is not set."""
    status: SportsGameStatus | str
    """Where the game stands at the time asked."""
    status_detail: str | None
    """The clock or result, such as `8:27 - 1st Quarter` or `Final/OT`. `null` when none."""
    venue: str | None
    """The venue as captured. `null` when unknown."""
    notes: list[str]
    """Notes such as `World Series - Game 4`."""
    neutral_site: bool | None
    """Whether the game is at a neutral site. `null` when unknown."""
    sides: list[SportsSide]
    """Both sides, home first. Empty in an individual sport."""
    entrants: list[SportsEntrant]
    """The athletes of an individual event, best placed first. Empty in a team sport."""
    period: int | None
    """The last period played (a set, round or lap) of an individual event. `null` in a team sport
    or before play."""
    method: str | None
    """How a bout ended, such as `KO/TKO: Punches`. `null` outside combat sports or before the result."""
    name: str | None
    """The tournament, Grand Prix or fight card of an individual event. `null` in a team sport."""
    end_date: dt.date | None
    """The last scheduled day of an event over several days; `date` is its first. `null` otherwise."""
    season: SportsSeason
    """The season the game belongs to."""
    periods: list[SportsPeriodScores]
    """Each side's score in each period. Empty before play."""
    box_score: list[SportsBoxLine]
    """Per-athlete statistics, by team, group, then order of play. Empty until available."""
    key_events: list[SportsKeyEvent]
    """Goals, cards and other key moments, in order. Empty where there are none."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsGame:
        return cls(
            id=_str(j["id"]),
            date=dt.date.fromisoformat(j["date"]),
            season_type=_opt(SportsSeasonType.read, j.get("season_type")),
            start=_opt(_wire.parse_instant, j.get("start")),
            status=SportsGameStatus.read(j["status"]),
            status_detail=_opt(_str, j.get("status_detail")),
            venue=_opt(_str, j.get("venue")),
            notes=_list(_str, j.get("notes", [])),
            neutral_site=_opt(_bool, j.get("neutral_site")),
            sides=_list(SportsSide.from_json, j.get("sides", [])),
            entrants=_list(SportsEntrant.from_json, j.get("entrants", [])),
            period=_opt(_uint, j.get("period")),
            method=_opt(_str, j.get("method")),
            name=_opt(_str, j.get("name")),
            end_date=_opt(dt.date.fromisoformat, j.get("end_date")),
            season=SportsSeason.from_json(j["season"]),
            periods=_list(SportsPeriodScores.from_json, j.get("periods", [])),
            box_score=_list(SportsBoxLine.from_json, j.get("box_score", [])),
            key_events=_list(SportsKeyEvent.from_json, j.get("key_events", [])),
        )


class SportsGameStatus(_Open):
    """Where a game stands."""

    SCHEDULED = "scheduled"
    IN_PROGRESS = "in_progress"
    FINAL = "final"
    POSTPONED = "postponed"
    CANCELED = "canceled"
    SUSPENDED = "suspended"


@dataclass(frozen=True, slots=True)
class SportsGameSummary:
    """A game in a list."""

    id: str
    """The game's page URL, `https://world.epochal.com/sports/<league>/games/<game>`."""
    date: dt.date
    """The scoreboard date."""
    season_type: SportsSeasonType | str | None
    """Whether the game is in the preseason, the regular season or the postseason. `null` for a
    league that does not have one, such as soccer."""
    start: dt.datetime | None
    """When the game starts. `null` when the time is not set."""
    status: SportsGameStatus | str
    """Where the game stands at the time asked."""
    status_detail: str | None
    """The clock or result, such as `8:27 - 1st Quarter` or `Final/OT`. `null` when none."""
    venue: str | None
    """The venue as captured. `null` when unknown."""
    notes: list[str]
    """Notes such as `World Series - Game 4`."""
    neutral_site: bool | None
    """Whether the game is at a neutral site. `null` when unknown."""
    sides: list[SportsSide]
    """Both sides, home first. Empty in an individual sport."""
    entrants: list[SportsEntrant]
    """The athletes of an individual event, best placed first. Empty in a team sport."""
    period: int | None
    """The last period played (a set, round or lap) of an individual event. `null` in a team sport
    or before play."""
    method: str | None
    """How a bout ended, such as `KO/TKO: Punches`. `null` outside combat sports or before the result."""
    name: str | None
    """The tournament, Grand Prix or fight card of an individual event. `null` in a team sport."""
    end_date: dt.date | None
    """The last scheduled day of an event over several days; `date` is its first. `null` otherwise."""
    season: SportsSeason | None
    """The season the game belongs to. Absent in a payload stored before the field existed."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsGameSummary:
        return cls(
            id=_str(j["id"]),
            date=dt.date.fromisoformat(j["date"]),
            season_type=_opt(SportsSeasonType.read, j.get("season_type")),
            start=_opt(_wire.parse_instant, j.get("start")),
            status=SportsGameStatus.read(j["status"]),
            status_detail=_opt(_str, j.get("status_detail")),
            venue=_opt(_str, j.get("venue")),
            notes=_list(_str, j.get("notes", [])),
            neutral_site=_opt(_bool, j.get("neutral_site")),
            sides=_list(SportsSide.from_json, j.get("sides", [])),
            entrants=_list(SportsEntrant.from_json, j.get("entrants", [])),
            period=_opt(_uint, j.get("period")),
            method=_opt(_str, j.get("method")),
            name=_opt(_str, j.get("name")),
            end_date=_opt(dt.date.fromisoformat, j.get("end_date")),
            season=_opt(SportsSeason.from_json, j.get("season")),
        )


@dataclass(frozen=True, slots=True)
class SportsGames:
    """The games of a scoreboard date range, oldest first, in dates of the league's local time zone."""

    games: list[SportsGameSummary]
    """The games, by start time. Empty on a range with none."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsGames:
        return cls(
            games=_list(SportsGameSummary.from_json, j.get("games", [])),
        )


class SportsHomeAway(_Open):
    """Whether a side plays at home."""

    HOME = "home"
    AWAY = "away"


@dataclass(frozen=True, slots=True)
class SportsInjury:
    """A player's injury note as the league's injury report published it."""

    athlete: EntityRef
    """The player; `id` is `null` when the athlete has no page."""
    position: str | None
    """The position, such as `G`. `null` when unknown."""
    status: str
    """The status as published, such as `Out`, `Day-To-Day` or `Questionable`."""
    injury: str | None
    """The injury, such as `Knee`. `null` when none is given."""
    side: str | None
    """The side, such as `Left`. `null` when none is given."""
    detail: str | None
    """The detail, such as `Sprain`. `null` when none is given."""
    expected_return: dt.date | None
    """The expected return date as published, which may be after the time asked. `null` when none."""
    comment: str | None
    """The report's short comment. `null` when none."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsInjury:
        return cls(
            athlete=EntityRef.from_json(j["athlete"]),
            position=_opt(_str, j.get("position")),
            status=_str(j["status"]),
            injury=_opt(_str, j.get("injury")),
            side=_opt(_str, j.get("side")),
            detail=_opt(_str, j.get("detail")),
            expected_return=_opt(dt.date.fromisoformat, j.get("expected_return")),
            comment=_opt(_str, j.get("comment")),
        )


@dataclass(frozen=True, slots=True)
class SportsKeyEvent:
    """A goal, a card or another key moment of a game."""

    kind: SportsKeyEventKind | str
    """What happened."""
    label: str
    """The moment as it is worded in the game, such as `Goal - Header`."""
    clock: str | None
    """The game clock, such as `45'+2'`. `null` when none."""
    team: EntityRef | None
    """The team it concerns. `null` when none."""
    athletes: list[EntityRef]
    """The athletes involved, in order of involvement: the scorer, then the assist, for a goal."""
    scoring: bool
    """Whether the moment scored."""
    own_goal: bool
    """Whether it was an own goal."""
    penalty_kick: bool
    """Whether it was a penalty kick."""
    shootout: bool
    """Whether it was in a shootout."""
    yellow_card: bool
    """Whether it was a yellow card."""
    red_card: bool
    """Whether it was a red card."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsKeyEvent:
        return cls(
            kind=SportsKeyEventKind.read(j["kind"]),
            label=_str(j["label"]),
            clock=_opt(_str, j.get("clock")),
            team=_opt(EntityRef.from_json, j.get("team")),
            athletes=_list(EntityRef.from_json, j.get("athletes", [])),
            scoring=_bool(j["scoring"]),
            own_goal=_bool(j["own_goal"]),
            penalty_kick=_bool(j["penalty_kick"]),
            shootout=_bool(j["shootout"]),
            yellow_card=_bool(j["yellow_card"]),
            red_card=_bool(j["red_card"]),
        )


class SportsKeyEventKind(_Open):
    """What happened at a key moment of a game."""

    GOAL = "goal"
    GOAL_HEADER = "goal_header"
    GOAL_VOLLEY = "goal_volley"
    GOAL_FREE_KICK = "goal_free_kick"
    OWN_GOAL = "own_goal"
    PENALTY_SCORED = "penalty_scored"
    PENALTY_SAVED = "penalty_saved"
    PENALTY_MISSED = "penalty_missed"
    PENALTY_HIT_WOODWORK = "penalty_hit_woodwork"
    YELLOW_CARD = "yellow_card"
    RED_CARD = "red_card"
    SUBSTITUTION = "substitution"
    KICKOFF = "kickoff"
    HALFTIME = "halftime"
    START_2ND_HALF = "start_2nd_half"
    END_REGULAR_TIME = "end_regular_time"
    END_MATCH = "end_match"
    START_SHOOTOUT = "start_shootout"
    START_DELAY = "start_delay"
    END_DELAY = "end_delay"
    VAR_GOAL_AWARDED = "var_goal_awarded"
    VAR_GOAL_NOT_AWARDED = "var_goal_not_awarded"
    VAR_PENALTY_AWARDED = "var_penalty_awarded"
    VAR_PENALTY_NOT_AWARDED = "var_penalty_not_awarded"
    VAR_RED_CARD_UPGRADE = "var_red_card_upgrade"


@dataclass(frozen=True, slots=True)
class SportsLeader:
    """One athlete's place in a statistic."""

    rank: int
    """The place, 1 for the leader."""
    athlete: EntityRef
    """The athlete."""
    team: EntityRef | None
    """The athlete's team at the time asked. `null` when the roster does not name one."""
    value: float | None
    """The figure as a number. A percentage is on a 0 to 100 scale."""
    text: str
    """The figure as shown: a percentage ends in `%`, a whole total has no decimals, and any other
    figure is shown as is, such as `29.8`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsLeader:
        return cls(
            rank=_uint(j["rank"]),
            athlete=EntityRef.from_json(j["athlete"]),
            team=_opt(EntityRef.from_json, j.get("team")),
            value=_opt(_float, j.get("value")),
            text=_str(j["text"]),
        )


@dataclass(frozen=True, slots=True)
class SportsLeaderStat:
    """One statistic and the athletes who lead it."""

    stat: str
    """The statistic in snake_case, such as `points`, `home_runs` or `passing_yards`."""
    leaders: list[SportsLeader]
    """The leaders, best first, at most 25."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsLeaderStat:
        return cls(
            stat=_str(j["stat"]),
            leaders=_list(SportsLeader.from_json, j.get("leaders", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsLeaders:
    """A season's statistical leaders, in the parts of the season they are listed for."""

    season: SportsSeason
    """The season of the leaders."""
    groups: list[SportsLeadersGroup]
    """One group per part of the season, preseason first."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsLeaders:
        return cls(
            season=SportsSeason.from_json(j["season"]),
            groups=_list(SportsLeadersGroup.from_json, j.get("groups", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsLeadersGroup:
    """The leaders of one part of a season."""

    season_type: SportsSeasonType | str | None
    """The part of the season. `null` for a league that does not have one, such as soccer."""
    stats: list[SportsLeaderStat]
    """Each statistic's leaders, by statistic name."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsLeadersGroup:
        return cls(
            season_type=_opt(SportsSeasonType.read, j.get("season_type")),
            stats=_list(SportsLeaderStat.from_json, j.get("stats", [])),
        )


class SportsPage(_Open):
    """Which page of the league a response is; it says which of `game`, `team` and `athlete` is filled.

    - `league`: The league itself.
    - `game`: A `/games/<id>` page.
    - `team`: A `/teams/<id>` page.
    - `athlete`: An `/athletes/<id>` page."""

    LEAGUE = "league"
    GAME = "game"
    TEAM = "team"
    ATHLETE = "athlete"


@dataclass(frozen=True, slots=True)
class SportsPeriodScores:
    """One side's score in each period."""

    team: EntityRef
    """The team."""
    scores: list[int]
    """The score of each period so far, in order."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsPeriodScores:
        return cls(
            team=EntityRef.from_json(j["team"]),
            scores=_list(_uint, j.get("scores", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsProperties:
    """What we hold for a sports league, as of the time asked. A game, team or athlete page is the
    league with that page's block filled, and `page` says which. `games` and `standings` are `null`
    unless the URL asks for them; a bare league URL carries the current standings and games."""

    page: SportsPage | str
    """Which page this is."""
    name: str
    """The league's name, such as `Premier League`."""
    sport: Sport | str
    """The sport."""
    country_code: str | None
    """ISO 3166-1 alpha-2 country code of the league. `null` for an international competition."""
    season: SportsSeason | None
    """The season in progress at the time asked, or the newest one before it. `null` when none."""
    latest_game_day: dt.date | None
    """The newest scoreboard date on or before the time asked with a game started by then, of the last seven game days. `null` when none."""
    next_game_day: dt.date | None
    """The first scoreboard date with a game still to play at the time asked. `null` when none."""
    games: SportsGames | None
    """The games of the `date` or `from`/`to` the URL asked for; on a bare league URL, those of
    `latest_game_day`. `null` otherwise."""
    standings: SportsStandings | None
    """The table of the season the URL asked for, or the current one. `null` with `date` or a range."""
    leaders: SportsLeaders | None
    """The season's statistical leaders, as of the time asked. The season is the one the URL
    asked for, or the current one. `null` when there are none, and with `date` or a range."""
    game: SportsGame | None
    """The game of a `/games/<id>` page. `null` on every other page."""
    team: SportsTeam | None
    """The team of a `/teams/<id>` page. `null` on every other page."""
    athlete: SportsAthlete | None
    """The athlete of an `/athletes/<id>` page. `null` on every other page."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsProperties:
        return cls(
            page=SportsPage.read(j["page"]),
            name=_str(j["name"]),
            sport=Sport.read(j["sport"]),
            country_code=_opt(_str, j.get("country_code")),
            season=_opt(SportsSeason.from_json, j.get("season")),
            latest_game_day=_opt(dt.date.fromisoformat, j.get("latest_game_day")),
            next_game_day=_opt(dt.date.fromisoformat, j.get("next_game_day")),
            games=_opt(SportsGames.from_json, j.get("games")),
            standings=_opt(SportsStandings.from_json, j.get("standings")),
            leaders=_opt(SportsLeaders.from_json, j.get("leaders")),
            game=_opt(SportsGame.from_json, j.get("game")),
            team=_opt(SportsTeam.from_json, j.get("team")),
            athlete=_opt(SportsAthlete.from_json, j.get("athlete")),
        )


@dataclass(frozen=True, slots=True)
class SportsRecord:
    """A team's line in the newest table at the time asked."""

    season: SportsSeason
    """The season of the table."""
    wins: int | None
    """Games won. `null` when not known."""
    losses: int | None
    """Games lost. `null` when not known."""
    stats: list[SportsStat]
    """The table's other columns."""
    group: str | None
    """The table group the team sits in, such as a conference. Left out when the table has none."""
    rank: int | None
    """The team's place in its group (1 is first), by the table's rank. Left out when it has
    none."""
    group_size: int | None
    """How many teams the group lists. Left out with `rank`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsRecord:
        return cls(
            season=SportsSeason.from_json(j["season"]),
            wins=_opt(_uint, j.get("wins")),
            losses=_opt(_uint, j.get("losses")),
            stats=_list(SportsStat.from_json, j.get("stats", [])),
            group=_opt(_str, j.get("group")),
            rank=_opt(_uint, j.get("rank")),
            group_size=_opt(_uint, j.get("group_size")),
        )


@dataclass(frozen=True, slots=True)
class SportsRosterEntry:
    """A player on a team's roster."""

    athlete: EntityRef
    """The player; `id` is `null` when the athlete has no page."""
    position: str | None
    """The position, such as `G`. `null` when unknown."""
    jersey: str | None
    """The jersey number as written (`00` differs from `0`). `null` when unknown."""
    status: SportsRosterStatus | str | None
    """The player's roster status. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsRosterEntry:
        return cls(
            athlete=EntityRef.from_json(j["athlete"]),
            position=_opt(_str, j.get("position")),
            jersey=_opt(_str, j.get("jersey")),
            status=_opt(SportsRosterStatus.read, j.get("status")),
        )


class SportsRosterStatus(_Open):
    """A player's roster status."""

    ACTIVE = "active"
    PRACTICE_SQUAD = "practice_squad"
    DAY_TO_DAY = "day_to_day"
    FREE_AGENT = "free_agent"


@dataclass(frozen=True, slots=True)
class SportsSeason:
    """A season, named by the year it starts in."""

    label: str
    """How the league writes the season: `2026-27` for one that spans years, `2026` for one that does not."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsSeason:
        return cls(
            label=_str(j["label"]),
        )


class SportsSeasonType(_Open):
    """Which part of its season a game belongs to."""

    PRESEASON = "preseason"
    REGULAR = "regular"
    POSTSEASON = "postseason"


@dataclass(frozen=True, slots=True)
class SportsSide:
    """One side of a game."""

    team: EntityRef
    """The team."""
    home_away: SportsHomeAway | str | None
    """`null` at a neutral site or when not known."""
    score: int | None
    """The score at the time asked. `null` before play."""
    winner: bool | None
    """Whether the side won. `null` until the game is final."""
    periods: list[int]
    """The score of each period so far, in order. Empty before play or when there are none."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsSide:
        return cls(
            team=EntityRef.from_json(j["team"]),
            home_away=_opt(SportsHomeAway.read, j.get("home_away")),
            score=_opt(_uint, j.get("score")),
            winner=_opt(_bool, j.get("winner")),
            periods=_list(_uint, j.get("periods", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsStandings:
    """A season's table, in groups such as conferences."""

    season: SportsSeason
    """The season of the table."""
    groups: list[SportsStandingsGroup]
    """The groups of the table. One group, named `null`, when the league has no split."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsStandings:
        return cls(
            season=SportsSeason.from_json(j["season"]),
            groups=_list(SportsStandingsGroup.from_json, j.get("groups", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsStandingsGroup:
    """A group of a table."""

    name: str | None
    """The group's name, such as `Western Conference` or `Driver Standings`. `null` when unnamed."""
    rows: list[SportsStandingsRow]
    """The rows, by rank where the sport gives one, else by wins."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsStandingsGroup:
        return cls(
            name=_opt(_str, j.get("name")),
            rows=_list(SportsStandingsRow.from_json, j.get("rows", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsStandingsRow:
    """One team's or athlete's line in a table."""

    team: EntityRef | None
    """The team. `null` on an athlete's row."""
    athlete: EntityRef | None
    """The athlete of an individual sport's row, such as a Formula 1 driver. `null` on a team's row."""
    wins: int | None
    """Games won. `null` when not known."""
    losses: int | None
    """Games lost. `null` when not known."""
    stats: list[SportsStat]
    """The table's other columns, such as `streak` or `points`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsStandingsRow:
        return cls(
            team=_opt(EntityRef.from_json, j.get("team")),
            athlete=_opt(EntityRef.from_json, j.get("athlete")),
            wins=_opt(_uint, j.get("wins")),
            losses=_opt(_uint, j.get("losses")),
            stats=_list(SportsStat.from_json, j.get("stats", [])),
        )


@dataclass(frozen=True, slots=True)
class SportsStat:
    """One statistic: a table column or a box-score figure, named the same way in every sport."""

    name: SportsStatName | str
    """The statistic, such as `field_goals_made` or `streak`."""
    value: float | None
    """The value as a number. `null` when the figure is not a number, such as `L1`, `19-4` or `-`."""
    text: str | None
    """The figure as shown, such as `+97`, `16:11`, `L1` or `19-4`. `null` only when there is
    none."""
    unit: SportsStatUnit | str | None
    """The unit of `value`. `null` for a count or a unitless number."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsStat:
        return cls(
            name=SportsStatName.read(j["name"]),
            value=_opt(_float, j.get("value")),
            text=_opt(_str, j.get("text")),
            unit=_opt(SportsStatUnit.read, j.get("unit")),
        )


class SportsStatGroup(_Open):
    """A group of box-score statistics."""

    PASSING = "passing"
    RUSHING = "rushing"
    RECEIVING = "receiving"
    DEFENSIVE = "defensive"
    FUMBLES = "fumbles"
    INTERCEPTIONS = "interceptions"
    KICK_RETURNS = "kick_returns"
    PUNT_RETURNS = "punt_returns"
    KICKING = "kicking"
    PUNTING = "punting"
    BATTING = "batting"
    PITCHING = "pitching"
    FORWARDS = "forwards"
    DEFENSES = "defenses"
    GOALIES = "goalies"
    GENERAL = "general"


class SportsStatName(_Open):
    """A statistic's snake_case name, such as `field_goals_made` or `streak`."""

    ADJ_QBR = "adj_qbr"
    ADVANCED = "advanced"
    APPEARANCES = "appearances"
    ASSISTS = "assists"
    AT_BATS = "at_bats"
    AVG = "avg"
    AVG_POINTS_AGAINST = "avg_points_against"
    AVG_POINTS_FOR = "avg_points_for"
    AWAY = "away"
    BEHINDS = "behinds"
    BLOCKED_SHOTS = "blocked_shots"
    BLOCKS = "blocks"
    BONUS_POINTS = "bonus_points"
    BONUS_POINTS_LOSING = "bonus_points_losing"
    BONUS_POINTS_TRY = "bonus_points_try"
    BOUNCES = "bounces"
    CENTRE_CLEARANCES = "centre_clearances"
    CHAMPIONSHIP_PTS = "championship_pts"
    CLANGERS = "clangers"
    CLEAN_BREAKS = "clean_breaks"
    CLINCHER = "clincher"
    COMPLETIONS = "completions"
    CONTESTED_MARKS = "contested_marks"
    CONTESTED_POSSESSIONS = "contested_possessions"
    CONVERSION_GOALS = "conversion_goals"
    DEDUCTIONS = "deductions"
    DEFENSIVE_REBOUNDS = "defensive_rebounds"
    DEFENSIVE_TOUCHDOWNS = "defensive_touchdowns"
    DIFFERENTIAL = "differential"
    DISPOSAL_EFFICIENCY = "disposal_efficiency"
    DISPOSALS = "disposals"
    DIVISION_GAMES_BEHIND = "division_games_behind"
    DIVISION_LOSSES = "division_losses"
    DIVISION_PERCENT = "division_percent"
    DIVISION_RECORD = "division_record"
    DIVISION_TIED = "division_tied"
    DIVISION_TIES = "division_ties"
    DIVISION_WIN_PERCENT = "division_win_percent"
    DIVISION_WINS = "division_wins"
    DROP_GOALS_CONVERTED = "drop_goals_converted"
    EARNED_RUNS = "earned_runs"
    ERA = "era"
    EVEN_STRENGTH_SAVES = "even_strength_saves"
    EVEN_STRENGTH_TIME_ON_ICE = "even_strength_time_on_ice"
    EXTRA_POINTS_ATTEMPTED = "extra_points_attempted"
    EXTRA_POINTS_MADE = "extra_points_made"
    FACEOFF_PERCENT = "faceoff_percent"
    FACEOFFS_LOST = "faceoffs_lost"
    FACEOFFS_WON = "faceoffs_won"
    FIELD_GOAL_PCT = "field_goal_pct"
    FIELD_GOALS_ATTEMPTED = "field_goals_attempted"
    FIELD_GOALS_MADE = "field_goals_made"
    FORM = "form"
    FOULS = "fouls"
    FOULS_COMMITTED = "fouls_committed"
    FOULS_SUFFERED = "fouls_suffered"
    FREE_THROWS_ATTEMPTED = "free_throws_attempted"
    FREE_THROWS_MADE = "free_throws_made"
    FREES_AGAINST = "frees_against"
    FREES_FOR = "frees_for"
    FUMBLES = "fumbles"
    FUMBLES_LOST = "fumbles_lost"
    FUMBLES_RECOVERED = "fumbles_recovered"
    GAMES_AHEAD = "games_ahead"
    GAMES_BEHIND = "games_behind"
    GAMES_BYE = "games_bye"
    GAMES_DRAWN = "games_drawn"
    GAMES_LOST = "games_lost"
    GAMES_PLAYED = "games_played"
    GAMES_WON = "games_won"
    GIVEAWAYS = "giveaways"
    GOAL_ACCURACY = "goal_accuracy"
    GOAL_ASSISTS = "goal_assists"
    GOALS = "goals"
    GOALS_AGAINST = "goals_against"
    GOALS_CONCEDED = "goals_conceded"
    GROSS_AVG_PUNT_YARDS = "gross_avg_punt_yards"
    HANDBALLS = "handballs"
    HITOUTS = "hitouts"
    HITS = "hits"
    HOME = "home"
    HOME_LOSSES = "home_losses"
    HOME_RUNS = "home_runs"
    HOME_TIES = "home_ties"
    HOME_WINS = "home_wins"
    HURRIES = "hurries"
    INNINGS = "innings"
    INSIDE_FIFTIES = "inside_fifties"
    INTERCEPTION_TOUCHDOWNS = "interception_touchdowns"
    INTERCEPTION_YARDS = "interception_yards"
    INTERCEPTIONS = "interceptions"
    INTRADIVISION = "intradivision"
    INTRALEAGUE = "intraleague"
    KICK_RETURN_TOUCHDOWNS = "kick_return_touchdowns"
    KICK_RETURN_YARDS = "kick_return_yards"
    KICK_RETURNS = "kick_returns"
    KICKS = "kicks"
    LAST_TEN_GAMES = "last_ten_games"
    LEAGUE_WIN_PERCENT = "league_win_percent"
    LINEOUT_WON_STEAL = "lineout_won_steal"
    LINEOUTS_WON = "lineouts_won"
    LOCKED_DIV_RANK = "locked_div_rank"
    LONG_FIELD_GOAL_MADE = "long_field_goal_made"
    LONG_KICK_RETURN = "long_kick_return"
    LONG_PUNT = "long_punt"
    LONG_PUNT_RETURN = "long_punt_return"
    LONG_RECEPTION = "long_reception"
    LONG_RUSHING = "long_rushing"
    LOSSES = "losses"
    MAGIC_NUMBER_DIVISION = "magic_number_division"
    MAGIC_NUMBER_WILDCARD = "magic_number_wildcard"
    MARKS = "marks"
    MARKS_INSIDE_FIFTY = "marks_inside_fifty"
    MAULS_TOTAL = "mauls_total"
    MAULS_WON = "mauls_won"
    METRES = "metres"
    MINUTES = "minutes"
    MISSED_TACKLES = "missed_tackles"
    OFFENSIVE_REBOUNDS = "offensive_rebounds"
    OFFLOAD = "offload"
    OFFSIDES = "offsides"
    ON_BASE_PCT = "on_base_pct"
    ONE_PERCENTERS = "one_percenters"
    OT_LOSSES = "ot_losses"
    OT_WINS = "ot_wins"
    OVERALL = "overall"
    OVERTIME_LOSSES = "overtime_losses"
    OVERTIME_WINS = "overtime_wins"
    OWN_GOALS = "own_goals"
    PASSES = "passes"
    PASSES_DEFENDED = "passes_defended"
    PASSING_ATTEMPTS = "passing_attempts"
    PASSING_TOUCHDOWNS = "passing_touchdowns"
    PASSING_YARDS = "passing_yards"
    PENALTIES = "penalties"
    PENALTIES_CONCEDED = "penalties_conceded"
    PENALTY_GOALS = "penalty_goals"
    PENALTY_KILL_PCT = "penalty_kill_pct"
    PENALTY_MINUTES = "penalty_minutes"
    PERCENTAGE = "percentage"
    PITCHES = "pitches"
    PLAYOFF_PERCENT = "playoff_percent"
    PLAYOFF_SEED = "playoff_seed"
    PLUS_MINUS = "plus_minus"
    POINT_DIFFERENTIAL = "point_differential"
    POINTS = "points"
    POINTS_AGAINST = "points_against"
    POINTS_DIFF = "points_diff"
    POINTS_DIFFERENCE = "points_difference"
    POINTS_FOR = "points_for"
    POSSESSION = "possession"
    POWER_PLAY_GOALS = "power_play_goals"
    POWER_PLAY_OPPORTUNITIES = "power_play_opportunities"
    POWER_PLAY_PCT = "power_play_pct"
    POWER_PLAY_SAVES = "power_play_saves"
    POWER_PLAY_TIME_ON_ICE = "power_play_time_on_ice"
    PPG = "ppg"
    PUNT_RETURN_TOUCHDOWNS = "punt_return_touchdowns"
    PUNT_RETURN_YARDS = "punt_return_yards"
    PUNT_RETURNS = "punt_returns"
    PUNT_YARDS = "punt_yards"
    PUNTS = "punts"
    PUNTS_INSIDE_20 = "punts_inside_20"
    QB_HITS = "qb_hits"
    QB_RATING = "qb_rating"
    RANK = "rank"
    RANK_CHANGE = "rank_change"
    RBIS = "rbis"
    REBOUND_FIFTIES = "rebound_fifties"
    REBOUNDS = "rebounds"
    RECEIVING_TARGETS = "receiving_targets"
    RECEIVING_TOUCHDOWNS = "receiving_touchdowns"
    RECEIVING_YARDS = "receiving_yards"
    RECEPTIONS = "receptions"
    RED_CARDS = "red_cards"
    REG_LOSSES = "reg_losses"
    REG_WINS = "reg_wins"
    ROAD = "road"
    ROAD_LOSSES = "road_losses"
    ROAD_TIES = "road_ties"
    ROAD_WINS = "road_wins"
    ROT_LOSSES = "rot_losses"
    ROT_WINS = "rot_wins"
    RUCKS_TOTAL = "rucks_total"
    RUCKS_WON = "rucks_won"
    RUNS = "runs"
    RUSHING_ATTEMPTS = "rushing_attempts"
    RUSHING_TOUCHDOWNS = "rushing_touchdowns"
    RUSHING_YARDS = "rushing_yards"
    SACK_YARDS_LOST = "sack_yards_lost"
    SACKS = "sacks"
    SAVE_PCT = "save_pct"
    SAVES = "saves"
    SCORE_INVOLVEMENTS = "score_involvements"
    SCRUMS_TOTAL = "scrums_total"
    SCRUMS_WON = "scrums_won"
    SHIFTS = "shifts"
    SHOOTOUT_GOALS = "shootout_goals"
    SHOOTOUT_LOSSES = "shootout_losses"
    SHOOTOUT_SAVES = "shootout_saves"
    SHOOTOUT_SHOTS_AGAINST = "shootout_shots_against"
    SHOOTOUT_WINS = "shootout_wins"
    SHORT_HANDED_SAVES = "short_handed_saves"
    SHORT_HANDED_TIME_ON_ICE = "short_handed_time_on_ice"
    SHOTS_AGAINST = "shots_against"
    SHOTS_FACED = "shots_faced"
    SHOTS_MISSED = "shots_missed"
    SHOTS_ON_TARGET = "shots_on_target"
    SHOTS_TOTAL = "shots_total"
    SLUG_AVG = "slug_avg"
    SOLO_TACKLES = "solo_tackles"
    STEALS = "steals"
    STOPPAGE_CLEARANCES = "stoppage_clearances"
    STREAK = "streak"
    STRIKEOUTS = "strikeouts"
    STRIKES = "strikes"
    SUB_INS = "sub_ins"
    TACKLES = "tackles"
    TACKLES_FOR_LOSS = "tackles_for_loss"
    TACKLES_INSIDE_FIFTY = "tackles_inside_fifty"
    TAKEAWAYS = "takeaways"
    TERRITORY = "territory"
    THREE_POINT_FIELD_GOALS_ATTEMPTED = "three_point_field_goals_attempted"
    THREE_POINT_FIELD_GOALS_MADE = "three_point_field_goals_made"
    TIES = "ties"
    TIME_ON_ICE = "time_on_ice"
    TIMES_SHORT_HANDED = "times_short_handed"
    TOTAL_CLEARANCES = "total_clearances"
    TOTAL_GOALS = "total_goals"
    TOTAL_KICKING_POINTS = "total_kicking_points"
    TOTAL_LINEOUTS = "total_lineouts"
    TOTAL_SHOTS = "total_shots"
    TOTAL_TACKLES = "total_tackles"
    TOUCHBACKS = "touchbacks"
    TRIES = "tries"
    TRIES_AGAINST = "tries_against"
    TRIES_DIFFERENCE = "tries_difference"
    TRIES_FOR = "tries_for"
    TRY_ASSISTS = "try_assists"
    TURNOVER_KNOCK_ON = "turnover_knock_on"
    TURNOVERS = "turnovers"
    UNCONTESTED_MARKS = "uncontested_marks"
    UNCONTESTED_POSSESSIONS = "uncontested_possessions"
    VS_AP_TOP_25 = "vs_ap_top_25"
    VS_CONF = "vs_conf"
    VS_DIV = "vs_div"
    VS_USA_RANKED_TEAMS = "vs_usa_ranked_teams"
    WALKS = "walks"
    WILD_CARD_PERCENT = "wild_card_percent"
    WIN_PERCENT = "win_percent"
    WINS = "wins"
    YARDS_PER_KICK_RETURN = "yards_per_kick_return"
    YARDS_PER_PASS_ATTEMPT = "yards_per_pass_attempt"
    YARDS_PER_PUNT_RETURN = "yards_per_punt_return"
    YARDS_PER_RECEPTION = "yards_per_reception"
    YARDS_PER_RUSH_ATTEMPT = "yards_per_rush_attempt"
    YELLOW_CARDS = "yellow_cards"
    YTD_GOALS = "ytd_goals"


class SportsStatUnit(_Open):
    """The unit of a statistic's value.

    - `pct`: A percentage, 0 to 100.
    - `ratio`: A fraction, 0 to 1.
    - `innings`: Innings, a third for each out: `1.2` innings pitched is 1.667."""

    SECONDS = "seconds"
    MINUTES = "minutes"
    YARDS = "yards"
    METRES = "metres"
    PCT = "pct"
    RATIO = "ratio"
    INNINGS = "innings"


@dataclass(frozen=True, slots=True)
class SportsTeam:
    """A team at the time asked."""

    name: str
    """The team's name at the time asked."""
    abbreviation: str | None
    """The team's abbreviation, such as `LAL`. `null` when unknown."""
    record: SportsRecord | None
    """The team's line in the newest table at the time asked. `null` when none."""
    roster: list[SportsRosterEntry]
    """The newest season's roster, by name. Empty when none is held."""
    injuries: list[SportsInjury]
    """The players on the team's injury list at the time asked, by name. Left out when none."""
    games: SportsGames | None
    """The team's games in the `from`/`to` the URL asked for; without them, or when a range holding
    the day asked has none, its last three started by the time asked and its next scheduled one.
    `null` when it has none within a year."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> SportsTeam:
        return cls(
            name=_str(j["name"]),
            abbreviation=_opt(_str, j.get("abbreviation")),
            record=_opt(SportsRecord.from_json, j.get("record")),
            roster=_list(SportsRosterEntry.from_json, j.get("roster", [])),
            injuries=_list(SportsInjury.from_json, j.get("injuries", [])),
            games=_opt(SportsGames.from_json, j.get("games")),
        )


@dataclass(frozen=True, slots=True)
class StockDividend:
    """A cash dividend."""

    ex_date: dt.date
    """The first session without the dividend."""
    amount: float
    """The cash amount per share, in the stock's currency."""
    pay_date: dt.date | None
    """The payment date. `null` when unknown."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockDividend:
        return cls(
            ex_date=dt.date.fromisoformat(j["ex_date"]),
            amount=_float(j["amount"]),
            pay_date=_opt(dt.date.fromisoformat, j.get("pay_date")),
        )


@dataclass(frozen=True, slots=True)
class StockIdentifiers:
    """The identifiers of a listing."""

    ticker: str | None
    """The ticker at the time asked. `null` for a pending stock with no proposed ticker."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockIdentifiers:
        return cls(
            ticker=_opt(_str, j.get("ticker")),
        )


@dataclass(frozen=True, slots=True)
class StockIntraday:
    """The latest traded price during or around the session, with the time it applies to. It can lag
    the time asked, more so for a stock that trades rarely."""

    as_of: dt.datetime
    """The time `price` applies to, never later than the time asked."""
    session: TradingSession | str
    """The part of the trading day `price` was traded in. `closed` when the time asked is outside
    trading hours, so `price` is the last trade of an earlier session."""
    price: float
    """The latest price."""
    previous_close: float | None
    """The close of the session before the one `price` belongs to. `null` without one."""
    change: float | None
    """`price` minus `previous_close`; on a first session, minus `ipo_price`. `null` without either."""
    change_pct: float | None
    """`change` as a percentage of `previous_close`, or of `ipo_price` on a first session.
    `null` without either."""
    high: float | None
    """The highest price of the regular session so far, which can still rise. `null` before the
    first trade of the regular session."""
    low: float | None
    """The lowest price of the regular session so far, which can still fall. `null` before the
    first trade of the regular session."""
    ohlc: StockIntradayOhlc | None
    """Always `null`. `latest` carries a session's open and close."""
    volume: int | None
    """Always `null`. `latest` carries a session's volume."""
    last_hour: StockLastHour | None
    """Always `null`."""
    five_minute: list[IntradayBar]
    """Always `[]`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockIntraday:
        return cls(
            as_of=_wire.parse_instant(j["as_of"]),
            session=TradingSession.read(j["session"]),
            price=_float(j["price"]),
            previous_close=_opt(_float, j.get("previous_close")),
            change=_opt(_float, j.get("change")),
            change_pct=_opt(_float, j.get("change_pct")),
            high=_opt(_float, j.get("high")),
            low=_opt(_float, j.get("low")),
            ohlc=_opt(StockIntradayOhlc.from_json, j.get("ohlc")),
            volume=_opt(_uint, j.get("volume")),
            last_hour=_opt(StockLastHour.from_json, j.get("last_hour")),
            five_minute=_list(IntradayBar.from_json, j.get("five_minute", [])),
        )


@dataclass(frozen=True, slots=True)
class StockIntradayOhlc:
    """The open, high, low and close of a session's intraday trading; no longer served."""

    open: float
    """The opening price."""
    high: float
    """The highest price."""
    low: float
    """The lowest price."""
    close: float
    """The closing price."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockIntradayOhlc:
        return cls(
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
        )


@dataclass(frozen=True, slots=True)
class StockLastHour:
    """Trading in the last hour up to `as_of`."""

    recent: list[StockMinuteClose]
    """The close of each of the last five minutes, oldest first."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockLastHour:
        return cls(
            recent=_list(StockMinuteClose.from_json, j.get("recent", [])),
        )


@dataclass(frozen=True, slots=True)
class StockMinuteClose:
    """The close of one minute."""

    time: dt.datetime
    """The start of the minute."""
    close: float
    """The last price in the minute."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockMinuteClose:
        return cls(
            time=_wire.parse_instant(j["time"]),
            close=_float(j["close"]),
        )


@dataclass(frozen=True, slots=True)
class StockOffering:
    """An initial public offering registered with the SEC, as public at the time asked. Each fact
    says when it became public; a fact not public yet is `null`."""

    registration: str
    """The SEC file number of the registration, such as `333-299633`."""
    status: OfferingStatusFact
    """Where the offering stands."""
    exchange: OfferingTextFact | None
    """The exchange the shares are to list on, as the filing names it, such as
    `Nasdaq Global Select Market`. `null` until one is named."""
    ticker: OfferingTextFact | None
    """The proposed ticker. `null` until one is named."""
    price_range: OfferingRangeFact | None
    """The newest price range per share. `null` until one is set."""
    expected_listing_date: OfferingDateFact | None
    """The expected first day of trading. `null` until one is given."""
    offer_price: OfferingPriceFact | None
    """The price per share the offering was sold at. `null` until it is priced."""
    filings: list[StockOfferingFiling]
    """The registration's public filings, oldest first."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockOffering:
        return cls(
            registration=_str(j["registration"]),
            status=OfferingStatusFact.from_json(j["status"]),
            exchange=_opt(OfferingTextFact.from_json, j.get("exchange")),
            ticker=_opt(OfferingTextFact.from_json, j.get("ticker")),
            price_range=_opt(OfferingRangeFact.from_json, j.get("price_range")),
            expected_listing_date=_opt(OfferingDateFact.from_json, j.get("expected_listing_date")),
            offer_price=_opt(OfferingPriceFact.from_json, j.get("offer_price")),
            filings=_list(StockOfferingFiling.from_json, j.get("filings", [])),
        )


@dataclass(frozen=True, slots=True)
class StockOfferingFiling:
    """A public filing of an offering's registration."""

    accession: str
    """The SEC accession number."""
    form: str
    """The SEC form type, such as `S-1`."""
    public_at: dt.datetime
    """When the SEC made it public."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockOfferingFiling:
        return cls(
            accession=_str(j["accession"]),
            form=_str(j["form"]),
            public_at=_wire.parse_instant(j["public_at"]),
        )


@dataclass(frozen=True, slots=True)
class StockPriceHistory:
    """Price rows over a range, daily or bucketed by `interval`, with the corporate actions inside it."""

    basis: PriceBasis | str
    """The basis of the bars."""
    from_: dt.date
    """The first date asked for, inclusive."""
    to: dt.date
    """The last date asked for, inclusive; the time asked when the URL names none."""
    bars: list[DailyBar]
    """One row per `interval` with a session, oldest first; at most 2,520 daily rows (ten years)."""
    splits: list[StockSplit]
    """Splits executed inside the range."""
    dividends: list[StockDividend]
    """Cash dividends with an ex-date inside the range."""
    interval: SeriesInterval | str | None = None
    """The span of each row of `bars`: a session (`1d`), a calendar week (`1w`) or a calendar
    month (`1mo`). A range longer than 31 days can return weekly or monthly rows. `null` means
    `1d`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockPriceHistory:
        return cls(
            basis=PriceBasis.read(j["basis"]),
            from_=dt.date.fromisoformat(j["from"]),
            to=dt.date.fromisoformat(j["to"]),
            interval=_opt(SeriesInterval.read, j.get("interval")),
            bars=_list(DailyBar.from_json, j.get("bars", [])),
            splits=_list(StockSplit.from_json, j.get("splits", [])),
            dividends=_list(StockDividend.from_json, j.get("dividends", [])),
        )


@dataclass(frozen=True, slots=True)
class StockPriceOnDate:
    """The session at or before the requested `date`."""

    basis: PriceBasis | str
    """The basis of `open`, `high`, `low`, `close` and `volume`."""
    requested_date: dt.date
    """The `date` the URL asked for."""
    date: dt.date
    """The session answered: the last one at or before `requested_date`."""
    open: float
    """The opening price."""
    high: float
    """The highest price."""
    low: float
    """The lowest price."""
    close: float
    """The closing price."""
    volume: int | None
    """Shares traded. `null` when it is not available."""
    close_split_adjusted: float
    """The close adjusted for splits visible at the time asked."""
    close_adjusted: float
    """The close adjusted for splits and dividends visible at the time asked."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockPriceOnDate:
        return cls(
            basis=PriceBasis.read(j["basis"]),
            requested_date=dt.date.fromisoformat(j["requested_date"]),
            date=dt.date.fromisoformat(j["date"]),
            open=_float(j["open"]),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_float(j["close"]),
            volume=_opt(_uint, j.get("volume")),
            close_split_adjusted=_float(j["close_split_adjusted"]),
            close_adjusted=_float(j["close_adjusted"]),
        )


@dataclass(frozen=True, slots=True)
class StockProperties:
    """A stock listing, followed across ticker changes, with its latest session, current quote, and
    the price on a date or the price history the URL asks for. A company that has filed to list and
    not yet traded is a stock too, carrying only its offering."""

    name: str
    """The issuer's name for the listing, at the time asked."""
    security_type: SecurityType | str | None
    """The kind of security. `null` when unknown."""
    identifiers: StockIdentifiers
    """The listing's identifiers."""
    issuer: EntityRef | None
    """The issuing company. `null` when it is not on record. Its `id` may be `null` even when the
    company has an organization page."""
    currency: str | None
    """The currency the stock trades in, such as `USD`. `null` when unknown."""
    delisted_on: dt.date | None
    """The date the listing was delisted. `null` while it trades."""
    latest: StockSession | None
    """The most recent trading session at the time asked. `null` when there is none."""
    range_52w: PriceRange | None
    """The lowest and highest price of the 12 months to `latest.date`. `null` when there is none."""
    intraday: StockIntraday | None
    """The latest traded price during or around the session, with the time it applies to. `null`
    when it is not available, and when the URL asks for `date` or `from`."""
    chart: PriceChart | None
    """Prices across the most recent session, for drawing a chart. `null` when there are too few
    prices."""
    price_on_date: StockPriceOnDate | None
    """The session on or before the `date` the URL asks for. `null` without `date`."""
    price_history: StockPriceHistory | None
    """Prices for the `from` and `to` the URL asks for, daily or bucketed by `interval`, with the
    splits and dividends in that range. `null` without `from`."""
    offering: StockOffering | None
    """The IPO registration on record, as public at the time asked. `null` when there is none."""
    ipo_price: OfferingPriceFact | None
    """The price per share the listing's initial public offering sold at. Absent when it is not
    known."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockProperties:
        return cls(
            name=_str(j["name"]),
            security_type=_opt(SecurityType.read, j.get("security_type")),
            identifiers=StockIdentifiers.from_json(j["identifiers"]),
            issuer=_opt(EntityRef.from_json, j.get("issuer")),
            currency=_opt(_str, j.get("currency")),
            delisted_on=_opt(dt.date.fromisoformat, j.get("delisted_on")),
            latest=_opt(StockSession.from_json, j.get("latest")),
            range_52w=_opt(PriceRange.from_json, j.get("range_52w")),
            intraday=_opt(StockIntraday.from_json, j.get("intraday")),
            chart=_opt(PriceChart.from_json, j.get("chart")),
            price_on_date=_opt(StockPriceOnDate.from_json, j.get("price_on_date")),
            price_history=_opt(StockPriceHistory.from_json, j.get("price_history")),
            offering=_opt(StockOffering.from_json, j.get("offering")),
            ipo_price=_opt(OfferingPriceFact.from_json, j.get("ipo_price")),
        )


@dataclass(frozen=True, slots=True)
class StockSession:
    """One daily trading session."""

    date: dt.date
    """The session's date, US/Eastern."""
    open: float | None
    """The session's opening price. `null` until it is available; it can be revised once the
    official opening price is published."""
    high: float
    """The session's highest price."""
    low: float
    """The session's lowest price."""
    close: float | None
    """The session's closing price. `null` until it is available; it can be revised once the
    official closing price is published."""
    volume: int | None
    """Shares traded in the session. `null` until it is available."""
    change: float | None
    """`close` minus the previous session's close; on a first session, minus `ipo_price`. `null`
    without either."""
    change_pct: float | None
    """`change` as a percentage of the previous session's close (of `ipo_price` on a first
    session): `-0.59` is -0.59 %. `null` without either."""
    closed_at: dt.datetime
    """When regular trading ended for the session."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockSession:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            open=_opt(_float, j.get("open")),
            high=_float(j["high"]),
            low=_float(j["low"]),
            close=_opt(_float, j.get("close")),
            volume=_opt(_uint, j.get("volume")),
            change=_opt(_float, j.get("change")),
            change_pct=_opt(_float, j.get("change_pct")),
            closed_at=_wire.parse_instant(j["closed_at"]),
        )


@dataclass(frozen=True, slots=True)
class StockSplit:
    """A stock split."""

    execution_date: dt.date
    """The first session at the new share count."""
    ratio: float
    """New shares per old share: `10` for a 10-for-1 split, `0.5` for a 1-for-2 reverse split."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> StockSplit:
        return cls(
            execution_date=dt.date.fromisoformat(j["execution_date"]),
            ratio=_float(j["ratio"]),
        )


@dataclass(frozen=True, slots=True)
class Temperature:
    """A temperature in both units. The report's own unit is exact, and the other is converted and
    rounded to 0.1."""

    c: float
    """Degrees Celsius."""
    f: float
    """Degrees Fahrenheit."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Temperature:
        return cls(
            c=_float(j["c"]),
            f=_float(j["f"]),
        )


class TradingSession(_Open):
    """The part of the trading day a price belongs to.

    - `pre`: Before the regular session.
    - `regular`: The regular session.
    - `after`: After the regular session closes.
    - `closed`: Outside trading hours."""

    PRE = "pre"
    REGULAR = "regular"
    AFTER = "after"
    CLOSED = "closed"


@dataclass(frozen=True, slots=True)
class WeatherCurrent:
    """The latest observation, or the model's estimate for a place with no station near it or whose
    station has filed nothing in the last 3 hours."""

    observed_at: dt.datetime
    """Observation time, or the time a model estimate is valid for."""
    temperature: Temperature
    """Air temperature."""
    model_estimate: bool
    """Whether the value is a model estimate, used when no station is near or none has filed in 3
    hours."""
    humidity_pct: float | None
    """Relative humidity, in percent. `null` when the report lacks a temperature or dew point."""
    wind: Wind | None
    """The wind. `null` when the report has no wind group."""
    condition: Condition | None
    """The weather or sky condition. `null` when the report has neither."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherCurrent:
        return cls(
            observed_at=_wire.parse_instant(j["observed_at"]),
            temperature=Temperature.from_json(j["temperature"]),
            model_estimate=_bool(j["model_estimate"]),
            humidity_pct=_opt(_float, j.get("humidity_pct")),
            wind=_opt(Wind.from_json, j.get("wind")),
            condition=_opt(Condition.from_json, j.get("condition")),
        )


@dataclass(frozen=True, slots=True)
class WeatherDay:
    """One local day: `today`, `yesterday`, or a row of `days`. A row of `days` is a calendar week or
    month when `days_interval` says so."""

    date: dt.date
    """The local date, or the first local date of a weekly or monthly row."""
    status: WeatherStatus | str | None
    """How final the row's observed figures are. `null` for a date after the instant."""
    model_estimate: bool
    """Whether the figures are a model estimate for a place with no station near it."""
    high: Temperature | None
    """The highest temperature observed in the row."""
    low: Temperature | None
    """The lowest temperature observed in the row."""
    precipitation: Precipitation | None
    """The row's total precipitation."""
    hourly: list[WeatherReading] | None
    """The day's observations. Filled only for a `?date=` of a day up to the instant."""
    end_date: dt.date | None = None
    """The last local date of a weekly or monthly row; `date` is the first. `null` on a daily row."""
    n_days: int | None = None
    """The number of days reported in the row. `null` on a daily row."""
    partial: bool | None = None
    """Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    the instant. `null` on a daily row."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherDay:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            status=_opt(WeatherStatus.read, j.get("status")),
            model_estimate=_bool(j["model_estimate"]),
            high=_opt(Temperature.from_json, j.get("high")),
            low=_opt(Temperature.from_json, j.get("low")),
            precipitation=_opt(Precipitation.from_json, j.get("precipitation")),
            hourly=_opt(lambda v: _list(WeatherReading.from_json, v), j.get("hourly")),
            end_date=_opt(dt.date.fromisoformat, j.get("end_date")),
            n_days=_opt(_uint, j.get("n_days")),
            partial=_opt(_bool, j.get("partial")),
        )


@dataclass(frozen=True, slots=True)
class WeatherForecast:
    """The forecast from the newest run published by the instant."""

    issued_at: dt.datetime
    """The initialization time of the run that `hourly` comes from."""
    hourly: list[WeatherForecastStep]
    """The next 48 hours, every 3 hours."""
    daily: list[WeatherForecastDay]
    """Up to 15 local days from today, each from the newest run that covers it."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherForecast:
        return cls(
            issued_at=_wire.parse_instant(j["issued_at"]),
            hourly=_list(WeatherForecastStep.from_json, j.get("hourly", [])),
            daily=_list(WeatherForecastDay.from_json, j.get("daily", [])),
        )


@dataclass(frozen=True, slots=True)
class WeatherForecastDay:
    """The forecast of one local day: a row of `forecast.daily`."""

    date: dt.date
    """The local date."""
    high: Temperature
    """Forecast high."""
    low: Temperature
    """Forecast low."""
    precipitation: Precipitation
    """Forecast precipitation."""
    condition: Condition | None
    """The day's most significant weather condition."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherForecastDay:
        return cls(
            date=dt.date.fromisoformat(j["date"]),
            high=Temperature.from_json(j["high"]),
            low=Temperature.from_json(j["low"]),
            precipitation=Precipitation.from_json(j["precipitation"]),
            condition=_opt(Condition.from_json, j.get("condition")),
        )


@dataclass(frozen=True, slots=True)
class WeatherForecastStep:
    """One forecast step."""

    time: dt.datetime
    """The end of the step."""
    temperature: Temperature
    """Temperature at the end of the step."""
    precipitation: Precipitation
    """Precipitation in the step."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherForecastStep:
        return cls(
            time=_wire.parse_instant(j["time"]),
            temperature=Temperature.from_json(j["temperature"]),
            precipitation=Precipitation.from_json(j["precipitation"]),
        )


@dataclass(frozen=True, slots=True)
class WeatherProperties:
    """A place's weather at the instant. It holds the latest report, today's and yesterday's observed
    figures, and the forecast, or the observed days of a date or range. Today is the local day of
    the instant. The place is a city, a smaller town, or a landmark. A block is `null` when the
    view doesn't ask for it or the place has no data for it. No block names the source of its
    values."""

    name: str
    """The place's name."""
    country_code: str
    """ISO 3166-1 alpha-2 country code."""
    region: str | None
    """The first-level administrative area, such as a state. `null` when unknown."""
    location: GeoPoint
    """The place's coordinates, to two decimals."""
    timezone: str
    """The IANA time zone. Every local date in these properties is in it."""
    current: WeatherCurrent | None
    """The latest report. Filled in the default view, and for a `?date=` of today or a later day
    that a run covers."""
    today: WeatherDay | None
    """Today so far. Filled in the default view only."""
    yesterday: WeatherDay | None
    """The local day before `today`. Filled in the default view only."""
    forecast: WeatherForecast | None
    """The forecast from the newest run published by the instant. Filled in the default view, for a
    `?date=` of today or a later day that a run covers, and for a `?from=&to=` that ends after
    today, with `daily` cut to the range."""
    days: list[WeatherDay] | None
    """The days of `?date=` (one) or `?from=&to=` (each local day of the range up to today, or
    each week or month when `days_interval` says so), oldest first. `null` in the default view
    and for a range that starts after today."""
    days_interval: SeriesInterval | str | None = None
    """The span of each row of `days`: a local day (`1d`), a calendar week (`1w`) or a calendar
    month (`1mo`). A `?from=&to=` longer than 31 days can return weekly or monthly rows. `null`
    means `1d`."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherProperties:
        return cls(
            name=_str(j["name"]),
            country_code=_str(j["country_code"]),
            region=_opt(_str, j.get("region")),
            location=GeoPoint.from_json(j["location"]),
            timezone=_str(j["timezone"]),
            current=_opt(WeatherCurrent.from_json, j.get("current")),
            today=_opt(WeatherDay.from_json, j.get("today")),
            yesterday=_opt(WeatherDay.from_json, j.get("yesterday")),
            forecast=_opt(WeatherForecast.from_json, j.get("forecast")),
            days_interval=_opt(SeriesInterval.read, j.get("days_interval")),
            days=_opt(lambda v: _list(WeatherDay.from_json, v), j.get("days")),
        )


@dataclass(frozen=True, slots=True)
class WeatherReading:
    """One observation of a day."""

    time: dt.datetime
    """Observation time."""
    temperature: Temperature
    """Air temperature."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> WeatherReading:
        return cls(
            time=_wire.parse_instant(j["time"]),
            temperature=Temperature.from_json(j["temperature"]),
        )


class WeatherStatus(_Open):
    """How final a day's observed figures are.

    - `preliminary`: Issued during the day, before the figure is settled.
    - `final`: The settled figure, or a correction of it.
    - `not_reported`: No report is visible at the instant."""

    PRELIMINARY = "preliminary"
    FINAL = "final"
    NOT_REPORTED = "not_reported"


class Weekday(_Open):
    """A day of the week. Values not listed may appear."""

    MONDAY = "monday"
    TUESDAY = "tuesday"
    WEDNESDAY = "wednesday"
    THURSDAY = "thursday"
    FRIDAY = "friday"
    SATURDAY = "saturday"
    SUNDAY = "sunday"


@dataclass(frozen=True, slots=True)
class Wind:
    """A wind's speed and direction."""

    speed_kmh: float
    """Sustained speed, km/h."""
    speed_mph: float
    """Sustained speed, mph."""
    direction_deg: int | None
    """The direction the wind blows from, in degrees clockwise from north. `null` for a calm or
    variable wind."""

    @classmethod
    def from_json(cls, j: dict[str, Any]) -> Wind:
        return cls(
            speed_kmh=_float(j["speed_kmh"]),
            speed_mph=_float(j["speed_mph"]),
            direction_deg=_opt(_uint, j.get("direction_deg")),
        )


@dataclass(frozen=True, slots=True)
class UnknownProperties:
    """The ``properties`` of a ``type``, or a ``schema_version`` of one, that this
    version doesn't model, as sent. ``type`` and ``schema_version`` are the entity's; a
    modeled ``type`` with another ``schema_version`` is a layout this version wasn't
    generated from, older or newer."""

    type: str
    schema_version: int
    properties: dict[str, Any]


TypedEntity: TypeAlias = (
    OrganizationProperties
    | PersonProperties
    | StockProperties
    | CryptoProperties
    | WeatherProperties
    | PlaceProperties
    | SportsProperties
    | UnknownProperties
)
"""An entity's ``properties``, read into the class its ``type`` names. It holds
``properties`` only: ``id``, ``type``, ``schema_version`` and ``updated_at`` stay on the
:class:`~epochal.api.web.Entity`. Fields this version doesn't model are left
out; ``Entity.properties`` keeps them."""

_READERS: dict[tuple[str, int], Callable[[dict[str, Any]], TypedEntity]] = {
    ("organization", 1): OrganizationProperties.from_json,
    ("person", 1): PersonProperties.from_json,
    ("stock", 1): StockProperties.from_json,
    ("crypto", 1): CryptoProperties.from_json,
    ("weather", 1): WeatherProperties.from_json,
    ("place", 1): PlaceProperties.from_json,
    ("sports", 1): SportsProperties.from_json,
}


def typed(kind: str, schema_version: int, properties: dict[str, Any]) -> TypedEntity:
    """``properties`` read into the class of ``kind`` at layout ``schema_version``;
    :class:`UnknownProperties` for a kind or layout this version doesn't model. Raises
    :class:`~epochal.api.DecodeError` when they don't match the documented layout."""
    read = _READERS.get((kind, schema_version))
    if read is None:
        return UnknownProperties(kind, schema_version, properties)
    try:
        return read(properties)
    except (KeyError, TypeError, ValueError, OverflowError, AttributeError) as e:
        raise DecodeError(f"unreadable {kind} properties: {e!r}") from e
