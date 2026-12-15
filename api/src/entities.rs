//! Generated from spec/entities.json by python/scripts/entities.py; edit that script, then run it.
//!
//! The typed layout of each public entity type's `properties`, from
//! [`Entity::typed`](super::web::Entity::typed). Every enum is open: a value this
//! version doesn't name reads as `Other`, keeping the value as sent.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// A postal address. Any part may be `null`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Address {
    /// The whole address on one line.
    pub formatted: Option<String>,
    /// Street and number.
    pub street: Option<String>,
    /// City or town.
    pub city: Option<String>,
    /// State, province, or equivalent.
    pub region: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// ISO 3166-1 alpha-2 country code.
    pub country_code: Option<String>,
}

/// A WMO weather code and its label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Condition {
    /// The WMO weather code (code table 4677, 0–99).
    pub code: u64,
    /// The code in words, such as `Partly cloudy`.
    pub label: String,
}

/// One row of a crypto price history, in its `currency`: a UTC day's prices, or a week's or
/// month's when the history's `interval` says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoDailyBar {
    /// The UTC day, or the first UTC day of a weekly or monthly row.
    pub date: NaiveDate,
    /// The first price of the row.
    pub open: f64,
    /// The highest price in the row.
    pub high: f64,
    /// The lowest price in the row.
    pub low: f64,
    /// The last price of the row.
    pub close: f64,
    /// The coin traded in the row, in coin units to two decimals.
    pub volume: f64,
    /// The currency of the row's prices.
    pub currency: Currency,
    /// The last UTC day with data in the row; `date` is the first. `null` on a daily row.
    pub end_date: Option<NaiveDate>,
    /// The number of UTC days with data in the row. `null` on a daily row.
    pub n_days: Option<u64>,
    /// Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    /// the instant. `null` on a daily row.
    pub partial: Option<bool>,
}

/// One UTC day of trading, rolled up from 1-minute bars.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoDay {
    /// The UTC day.
    pub date: NaiveDate,
    /// The price at the start of the day's first bar.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The price at the end of the day's last bar, or the last price while `partial` is true.
    pub close: f64,
    /// The coin traded, in coin units to two decimals.
    pub volume: f64,
    /// The value traded in `currency`, to two decimals. `null` when the market does not publish it.
    pub quote_volume: Option<f64>,
    /// The number of trades. `null` when the market does not publish it.
    pub trades: Option<u64>,
    /// The currency of the day's prices.
    pub currency: Currency,
    /// The previous UTC day's close. `null` without a previous day.
    pub previous_close: Option<f64>,
    /// `close` minus `previous_close`. `null` without a previous day.
    pub change: Option<f64>,
    /// `change` as a percentage of `previous_close`. `null` without a previous day.
    pub change_pct: Option<f64>,
    /// Whether the day's last bar is not yet published at the instant.
    pub partial: bool,
    /// The start of the last minute the day includes.
    pub through: DateTime<Utc>,
}

/// Price rows, one per UTC day with data, or per calendar week or month with data when
/// `interval` says so. The last row is cut short when the range reaches the instant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoPriceHistory {
    /// The first date asked for, inclusive.
    pub from: NaiveDate,
    /// The last date asked for, inclusive, clipped to the instant.
    pub to: NaiveDate,
    /// The span of each row of `bars`: a UTC day (`1d`), a calendar week (`1w`) or a calendar
    /// month (`1mo`). A range longer than 31 days can return weekly or monthly rows. `null` means
    /// `1d`.
    pub interval: Option<SeriesInterval>,
    /// One row per `interval` with data, oldest first.
    #[serde(default)]
    pub bars: Vec<CryptoDailyBar>,
}

/// The UTC day of the requested `date`, clipped to the instant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoPriceOnDate {
    /// The URL's `date`, or the day containing the instant when `date` is later than it.
    pub requested_date: NaiveDate,
    /// The UTC day returned, the same as `requested_date`.
    pub date: NaiveDate,
    /// The price at the start of the day's first bar.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The price at the end of the day's last bar, or the last price while `partial` is true.
    pub close: f64,
    /// The coin traded, in coin units to two decimals.
    pub volume: f64,
    /// The value traded in `currency`, to two decimals. `null` when the market does not publish it.
    pub quote_volume: Option<f64>,
    /// The number of trades. `null` when the market does not publish it.
    pub trades: Option<u64>,
    /// The currency of the day's prices.
    pub currency: Currency,
    /// The previous UTC day's close. `null` without a previous day.
    pub previous_close: Option<f64>,
    /// `close` minus `previous_close`. `null` without a previous day.
    pub change: Option<f64>,
    /// `change` as a percentage of `previous_close`. `null` without a previous day.
    pub change_pct: Option<f64>,
    /// Whether the day's last bar is not yet published at the instant.
    pub partial: bool,
    /// The start of the last minute the day includes.
    pub through: DateTime<Utc>,
}

/// The properties of a crypto asset, which is one coin, not a trading pair. They hold its latest
/// UTC day, the price at a minute, and the price on a date or the daily history that the URL asks
/// for. Each day is rolled up from 1-minute bars of the best market Epochal holds for that day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoProperties {
    /// The asset's name, such as `Bitcoin`.
    pub name: String,
    /// The asset's symbol at the instant, such as `BTC`.
    pub symbol: String,
    /// The currency of `latest` and `range_52w`, such as `USDT`. Every other priced object names
    /// its own currency, and `chart` is in the currency of `quote`.
    pub currency: Currency,
    /// Hours since the last trade (`latest.through`), rounded up, when that trade is more than 24
    /// hours before the instant. The price is then not current. `null` otherwise.
    pub stale_hours: Option<u64>,
    /// The UTC day that contains the instant, up to the instant. `null` when no price is visible.
    pub latest: Option<CryptoDay>,
    /// The low and high of the 365 UTC days to `latest.date`, in `currency`. `null` without `latest`.
    pub range_52w: Option<PriceRange>,
    /// The price at the URL's `at`, or at the latest minute when the URL has no `at`.
    pub quote: Option<CryptoQuote>,
    /// The price every hour over the 24 hours to `quote.at`, in the currency of `quote`. `null`
    /// when no minute in those hours is visible.
    pub chart: Option<PriceChart>,
    /// The UTC day of the URL's `date`, clipped to the instant. `null` without `date`.
    pub price_on_date: Option<CryptoPriceOnDate>,
    /// Price rows for the URL's `from` and `to`, daily or bucketed by `interval`. `null` without
    /// `from`.
    pub price_history: Option<CryptoPriceHistory>,
}

/// The price at one minute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CryptoQuote {
    /// The start of the minute. This is the URL's `at` rounded down to the minute, or
    /// `latest.through` when the URL has no `at`.
    pub at: DateTime<Utc>,
    /// The price at the end of the minute.
    pub price: f64,
    /// The currency of `price`.
    pub currency: Currency,
}

/// A currency: an ISO 4217 code, or a crypto quote asset such as `USDT`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Currency {
    /// `USD`.
    #[serde(rename = "USD")]
    Usd,
    /// `USDT`.
    #[serde(rename = "USDT")]
    Usdt,
    /// `EUR`.
    #[serde(rename = "EUR")]
    Eur,
    /// `GBP`.
    #[serde(rename = "GBP")]
    Gbp,
    /// `JPY`.
    #[serde(rename = "JPY")]
    Jpy,
    /// `CNY`.
    #[serde(rename = "CNY")]
    Cny,
    /// `CHF`.
    #[serde(rename = "CHF")]
    Chf,
    /// `CAD`.
    #[serde(rename = "CAD")]
    Cad,
    /// `AUD`.
    #[serde(rename = "AUD")]
    Aud,
    /// `NZD`.
    #[serde(rename = "NZD")]
    Nzd,
    /// `HKD`.
    #[serde(rename = "HKD")]
    Hkd,
    /// `SGD`.
    #[serde(rename = "SGD")]
    Sgd,
    /// `KRW`.
    #[serde(rename = "KRW")]
    Krw,
    /// `INR`.
    #[serde(rename = "INR")]
    Inr,
    /// `BRL`.
    #[serde(rename = "BRL")]
    Brl,
    /// `MXN`.
    #[serde(rename = "MXN")]
    Mxn,
    /// `ZAR`.
    #[serde(rename = "ZAR")]
    Zar,
    /// `SEK`.
    #[serde(rename = "SEK")]
    Sek,
    /// `NOK`.
    #[serde(rename = "NOK")]
    Nok,
    /// `DKK`.
    #[serde(rename = "DKK")]
    Dkk,
    /// `PLN`.
    #[serde(rename = "PLN")]
    Pln,
    /// `CZK`.
    #[serde(rename = "CZK")]
    Czk,
    /// `HUF`.
    #[serde(rename = "HUF")]
    Huf,
    /// `RON`.
    #[serde(rename = "RON")]
    Ron,
    /// `TRY`.
    #[serde(rename = "TRY")]
    Try,
    /// `ILS`.
    #[serde(rename = "ILS")]
    Ils,
    /// `IDR`.
    #[serde(rename = "IDR")]
    Idr,
    /// `MYR`.
    #[serde(rename = "MYR")]
    Myr,
    /// `PHP`.
    #[serde(rename = "PHP")]
    Php,
    /// `THB`.
    #[serde(rename = "THB")]
    Thb,
    /// `TWD`.
    #[serde(rename = "TWD")]
    Twd,
    /// `LKR`.
    #[serde(rename = "LKR")]
    Lkr,
    /// `ISK`.
    #[serde(rename = "ISK")]
    Isk,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// One row of a price history: a day's prices, or a week's or month's when the history's
/// `interval` says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DailyBar {
    /// The day, or the first day of the row's sessions in a weekly or monthly row.
    pub date: NaiveDate,
    /// The first price of the row.
    pub open: f64,
    /// The highest price in the row.
    pub high: f64,
    /// The lowest price in the row.
    pub low: f64,
    /// The last price of the row.
    pub close: f64,
    /// Units traded in the row. `null` when it is not available.
    pub volume: Option<u64>,
    /// The last day of the row's sessions; `date` is the first. `null` on a daily row.
    pub end_date: Option<NaiveDate>,
    /// The number of sessions with data in the row. `null` on a daily row.
    pub n_days: Option<u64>,
    /// Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    /// the time asked. `null` on a daily row.
    pub partial: Option<bool>,
}

/// A period of study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Education {
    /// The school. `null` when unnamed.
    pub school: Option<EntityRef>,
    /// The degree earned, as written, such as `MSEE`. `null` when unknown.
    pub degree: Option<String>,
    /// The field of study, as written. `null` when unknown.
    pub field_of_study: Option<String>,
    /// When the study started. `null` when unknown.
    pub start_date: Option<PartialDate>,
    /// When the study ended. `null` when unknown.
    pub end_date: Option<PartialDate>,
}

/// A reference to another entity or page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EntityRef {
    /// The entity's URL, such as `https://world.epochal.com/organization/<id>`, or the URL of a
    /// page of one. `null` when the reference has no link, even if the entity has a page.
    pub id: Option<String>,
    /// The name at the instant.
    pub name: String,
}

/// A position a person holds or held.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Experience {
    /// The job title. `null` when unknown.
    pub title: Option<String>,
    /// The employer. `null` when unnamed.
    pub organization: Option<EntityRef>,
    /// When the position started. `null` when unknown.
    pub start_date: Option<PartialDate>,
    /// When the position ended. `null` when ongoing or unknown.
    pub end_date: Option<PartialDate>,
    /// Whether the person holds the position now. `null` when unknown.
    pub is_current: Option<bool>,
    /// Where the position is based, as written. `null` when unknown.
    pub location: Option<String>,
    /// What the role involved, in the person's words. `null` when unknown.
    pub description: Option<String>,
}

/// A funding round.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FundingRound {
    /// The kind of round. `null` when unknown.
    pub round_type: Option<FundingRoundType>,
    /// The day the round was announced. `null` when unknown.
    pub announced_on: Option<NaiveDate>,
    /// The amount raised, in `currency`. `null` when undisclosed.
    pub amount: Option<f64>,
    /// The currency of `amount`. `null` exactly when `amount` is `null`.
    pub currency: Option<Currency>,
    /// The investors named for the round, in source order.
    #[serde(default)]
    pub investors: Vec<EntityRef>,
}

/// The kind of a funding round, from the source's funding types.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum FundingRoundType {
    /// `pre_seed`.
    #[serde(rename = "pre_seed")]
    PreSeed,
    /// `seed`.
    #[serde(rename = "seed")]
    Seed,
    /// `angel`.
    #[serde(rename = "angel")]
    Angel,
    /// `series_a`.
    #[serde(rename = "series_a")]
    SeriesA,
    /// `series_b`.
    #[serde(rename = "series_b")]
    SeriesB,
    /// `series_c`.
    #[serde(rename = "series_c")]
    SeriesC,
    /// `series_d`.
    #[serde(rename = "series_d")]
    SeriesD,
    /// `series_e`.
    #[serde(rename = "series_e")]
    SeriesE,
    /// `series_f`.
    #[serde(rename = "series_f")]
    SeriesF,
    /// `series_g`.
    #[serde(rename = "series_g")]
    SeriesG,
    /// `series_h`.
    #[serde(rename = "series_h")]
    SeriesH,
    /// `series_i`.
    #[serde(rename = "series_i")]
    SeriesI,
    /// `series_j`.
    #[serde(rename = "series_j")]
    SeriesJ,
    /// `series_unknown`.
    #[serde(rename = "series_unknown")]
    SeriesUnknown,
    /// `grant`.
    #[serde(rename = "grant")]
    Grant,
    /// `debt_financing`.
    #[serde(rename = "debt_financing")]
    DebtFinancing,
    /// `convertible_note`.
    #[serde(rename = "convertible_note")]
    ConvertibleNote,
    /// `equity_crowdfunding`.
    #[serde(rename = "equity_crowdfunding")]
    EquityCrowdfunding,
    /// `product_crowdfunding`.
    #[serde(rename = "product_crowdfunding")]
    ProductCrowdfunding,
    /// `private_equity`.
    #[serde(rename = "private_equity")]
    PrivateEquity,
    /// `corporate_round`.
    #[serde(rename = "corporate_round")]
    CorporateRound,
    /// `post_ipo_equity`.
    #[serde(rename = "post_ipo_equity")]
    PostIpoEquity,
    /// `post_ipo_debt`.
    #[serde(rename = "post_ipo_debt")]
    PostIpoDebt,
    /// `post_ipo_secondary`.
    #[serde(rename = "post_ipo_secondary")]
    PostIpoSecondary,
    /// `secondary_market`.
    #[serde(rename = "secondary_market")]
    SecondaryMarket,
    /// `non_equity_assistance`.
    #[serde(rename = "non_equity_assistance")]
    NonEquityAssistance,
    /// `initial_coin_offering`.
    #[serde(rename = "initial_coin_offering")]
    InitialCoinOffering,
    /// `undisclosed`.
    #[serde(rename = "undisclosed")]
    Undisclosed,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A point on Earth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GeoPoint {
    /// Latitude in degrees, north positive.
    pub lat: f64,
    /// Longitude in degrees, east positive.
    pub lon: f64,
}

/// The prices of a span that starts at an instant, such as five minutes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IntradayBar {
    /// The start of the span.
    pub time: DateTime<Utc>,
    /// The first price.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The last price.
    pub close: f64,
}

/// How well a person speaks a language, from the profile's five levels.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LanguageProficiency {
    /// `elementary`.
    #[serde(rename = "elementary")]
    Elementary,
    /// `limited_working`.
    #[serde(rename = "limited_working")]
    LimitedWorking,
    /// `professional_working`.
    #[serde(rename = "professional_working")]
    ProfessionalWorking,
    /// `full_professional`.
    #[serde(rename = "full_professional")]
    FullProfessional,
    /// `native_or_bilingual`.
    #[serde(rename = "native_or_bilingual")]
    NativeOrBilingual,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A date fact of an offering, with when it became public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OfferingDateFact {
    /// The date.
    pub value: NaiveDate,
    /// When this fact became public; for a fact from a filing, this is the filing's `public_at`.
    pub public_at: DateTime<Utc>,
}

/// A price per share, with when it became public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OfferingPriceFact {
    /// The price.
    pub value: f64,
    /// The currency, such as `USD`.
    pub currency: String,
    /// When this fact became public; for a fact from a filing, this is the filing's `public_at`.
    pub public_at: DateTime<Utc>,
}

/// A price range per share, with when it became public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OfferingRangeFact {
    /// The low end.
    pub low: f64,
    /// The high end.
    pub high: f64,
    /// The currency, such as `USD`.
    pub currency: String,
    /// When this fact became public; for a fact from a filing, this is the filing's `public_at`.
    pub public_at: DateTime<Utc>,
}

/// Where an offering stands.
///
/// - `filed`: The registration statement is public.
/// - `range_set`: A price range is public.
/// - `priced`: The offer price is public.
/// - `postponed`: The listing was put off.
/// - `withdrawn`: The registration was withdrawn.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OfferingStatus {
    /// `filed`.
    #[serde(rename = "filed")]
    Filed,
    /// `range_set`.
    #[serde(rename = "range_set")]
    RangeSet,
    /// `priced`.
    #[serde(rename = "priced")]
    Priced,
    /// `postponed`.
    #[serde(rename = "postponed")]
    Postponed,
    /// `withdrawn`.
    #[serde(rename = "withdrawn")]
    Withdrawn,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// An offering's status, with when it became public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OfferingStatusFact {
    /// The status.
    pub value: OfferingStatus,
    /// When this fact became public; for a fact from a filing, this is the filing's `public_at`.
    pub public_at: DateTime<Utc>,
}

/// A text fact of an offering, with when it became public.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OfferingTextFact {
    /// The value.
    pub value: String,
    /// When this fact became public; for a fact from a filing, this is the filing's `public_at`.
    pub public_at: DateTime<Utc>,
}

/// The properties of a company.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrganizationProperties {
    /// The company's common name, such as `NVIDIA`.
    pub name: String,
    /// The company's full legal name, such as `NVIDIA Corporation`. `null` when unknown.
    pub legal_name: Option<String>,
    /// What the company does, in its own words, as plain text. `null` when unknown.
    pub description: Option<String>,
    /// The company's one-line headline, in its own words. `null` when unknown.
    pub tagline: Option<String>,
    /// The website's host without scheme or path, such as `nvidia.com`. `null` when unknown.
    pub domain: Option<String>,
    /// The primary industry as the profile names it, such as `Computer Hardware Manufacturing`.
    /// `null` when unknown.
    pub industry: Option<String>,
    /// The specialties the company lists, distinct, in profile order.
    #[serde(default)]
    pub specialties: Vec<String>,
    /// The year it was founded. `null` when unknown.
    pub founded_year: Option<u64>,
    /// The number of employees on the profile. `null` when unknown.
    pub employee_count: Option<u64>,
    /// Where the company is headquartered. `null` when no part is known.
    pub headquarters: Option<Address>,
    /// The annual revenue band. `null` when unknown.
    pub revenue_range: Option<RevenueRange>,
    /// The stock ticker of the listing, such as `NVDA`. `null` when not listed or unknown.
    pub ticker: Option<String>,
    /// The listing's exchange code as the profile writes it, such as `NASDAQ`. `null` when unknown.
    pub exchange: Option<String>,
    /// The same round as `funding_rounds[0]`. `null` when `funding_rounds` is empty.
    pub latest_funding_round: Option<FundingRound>,
    /// Dated rounds announced on or before `updated_at`, newest first, without exact duplicates.
    #[serde(default)]
    pub funding_rounds: Vec<FundingRound>,
}

/// A date to the precision the source states: `1993`, `1993-04`, or `1993-04-05`.
pub type PartialDate = String;

/// A language a person speaks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLanguage {
    /// The language, such as `Spanish`.
    pub name: String,
    /// How well the person knows the language. `null` when unknown.
    pub proficiency: Option<LanguageProficiency>,
}

/// Where a person is based.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonLocation {
    /// The place as one line, such as `Austin, Texas, United States`. `null` when unknown.
    pub formatted: Option<String>,
    /// ISO 3166-1 alpha-2 country code, uppercase. `null` when unknown.
    pub country_code: Option<String>,
}

/// A post the person published.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonPost {
    /// The post's text, or the text it reposts when it adds none.
    pub text: String,
    /// The day it was posted.
    pub posted_on: NaiveDate,
    /// The number of likes. `null` when unknown.
    pub like_count: Option<u64>,
    /// The number of comments. `null` when unknown.
    pub comment_count: Option<u64>,
}

/// The properties of a person.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonProperties {
    /// The person's full name.
    pub name: String,
    /// A one-line professional summary. `null` when unknown.
    pub headline: Option<String>,
    /// The person's own description of themselves. `null` when unknown.
    pub summary: Option<String>,
    /// The industry as the profile names it. `null` when unknown.
    pub industry: Option<String>,
    /// Where the person is based. `null` when both parts are unknown.
    pub location: Option<PersonLocation>,
    /// The number of followers of the professional profile. `null` when unknown.
    pub follower_count: Option<u64>,
    /// Positions, current ones first, then the most recent end or start date first.
    #[serde(default)]
    pub experience: Vec<Experience>,
    /// Periods of study, most recent first.
    #[serde(default)]
    pub education: Vec<Education>,
    /// The skills the person lists, distinct, in profile order.
    #[serde(default)]
    pub skills: Vec<String>,
    /// Languages the person speaks, distinct by name.
    #[serde(default)]
    pub languages: Vec<PersonLanguage>,
    /// Recent posts dated on or before `updated_at`, newest first.
    #[serde(default)]
    pub posts: Vec<PersonPost>,
}

/// The hours a place is open on one weekday.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlaceOpeningHours {
    /// The weekday.
    pub day: Weekday,
    /// The hours as the map writes them, such as `9 am to 12 am`, or `Closed`.
    pub hours: String,
}

/// The properties of a place, which is a business or point of interest, as of the instant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlaceProperties {
    /// The place's name.
    pub name: String,
    /// The main category, as the map labels it, such as `Historical landmark`. It is normally
    /// `categories[0]`. `null` when unknown.
    pub category: Option<String>,
    /// Every category, main one first.
    #[serde(default)]
    pub categories: Vec<String>,
    /// What the place is, in a sentence or two. `null` when unknown.
    pub description: Option<String>,
    /// A longer account of the place, one paragraph per entry.
    #[serde(default)]
    pub summary: Vec<String>,
    /// The street address. `null` when no part is known.
    pub address: Option<Address>,
    /// The place's coordinates. `null` when unknown or out of range.
    pub location: Option<GeoPoint>,
    /// The phone number, as the map lists it. `null` when unknown.
    pub phone: Option<String>,
    /// The place's own website, a full URL. `null` when unknown.
    pub website: Option<String>,
    /// Opening hours per weekday, Monday first, in zero to seven rows.
    #[serde(default)]
    pub opening_hours: Vec<PlaceOpeningHours>,
    /// A summary of the place's reviews. `null` when neither score nor count is known.
    pub rating: Option<PlaceRating>,
    /// Whether the place is open.
    pub status: PlaceStatus,
}

/// A summary of a place's reviews.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlaceRating {
    /// The average star rating, 1 to 5. `null` when unknown.
    pub score: Option<f64>,
    /// How many reviews the place has. `null` when unknown.
    pub review_count: Option<u64>,
    /// Reviews per star level, from 1 to 5, ascending. It has exactly five rows, or none when unknown.
    #[serde(default)]
    pub distribution: Vec<PlaceStarCount>,
}

/// How many reviews gave one star level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlaceStarCount {
    /// The star level, 1 to 5.
    pub stars: u64,
    /// Reviews at that level.
    pub count: u64,
}

/// Whether a place is open.
///
/// - `closed`: Permanently closed.
/// - `removed`: Gone from the map.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PlaceState {
    /// `open`.
    #[serde(rename = "open")]
    Open,
    /// `temporarily_closed`.
    #[serde(rename = "temporarily_closed")]
    TemporarilyClosed,
    /// `closed`.
    #[serde(rename = "closed")]
    Closed,
    /// `removed`.
    #[serde(rename = "removed")]
    Removed,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A place's state and, when it is not open, when the map first showed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PlaceStatus {
    /// Whether the place is open.
    pub state: PlaceState,
    /// When the map first showed the current non-open state. `null` for an open place or when
    /// unknown.
    pub detected_at: Option<DateTime<Utc>>,
}

/// Precipitation in both units.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Precipitation {
    /// Millimeters.
    pub mm: f64,
    /// Inches.
    pub inch: f64,
}

/// How prices are adjusted for corporate actions visible at the time asked.
///
/// - `raw`: As traded.
/// - `split_adjusted`: Adjusted for splits.
/// - `adjusted`: Adjusted for splits and dividends.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PriceBasis {
    /// `raw`.
    #[serde(rename = "raw")]
    Raw,
    /// `split_adjusted`.
    #[serde(rename = "split_adjusted")]
    SplitAdjusted,
    /// `adjusted`.
    #[serde(rename = "adjusted")]
    Adjusted,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// Prices, oldest first. The field that holds the chart says what span it covers and how often.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PriceChart {
    /// One price per step that has one, oldest first.
    #[serde(default)]
    pub prices: Vec<PricePoint>,
}

/// A price at a point in time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PricePoint {
    /// The time of the price.
    pub time: DateTime<Utc>,
    /// The price.
    pub price: f64,
}

/// The lowest and highest price over a span.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PriceRange {
    /// The lowest low.
    pub low: f64,
    /// The highest high.
    pub high: f64,
}

/// An annual revenue band, in US dollars per year.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RevenueRange {
    /// The band's lower bound. `0` for the lowest band.
    pub min_usd: f64,
    /// The band's upper bound. `null` for the open top band.
    pub max_usd: Option<f64>,
}

/// The kind of security.
///
/// - `common_stock`: Common stock.
/// - `adr`: An American depositary receipt.
/// - `preferred`: Preferred stock.
/// - `etf`: An exchange-traded fund.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SecurityType {
    /// `common_stock`.
    #[serde(rename = "common_stock")]
    CommonStock,
    /// `adr`.
    #[serde(rename = "adr")]
    Adr,
    /// `preferred`.
    #[serde(rename = "preferred")]
    Preferred,
    /// `etf`.
    #[serde(rename = "etf")]
    Etf,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// The span one row of a range covers.
///
/// - `1d`: One day, or one session for a stock.
/// - `1w`: One calendar week, Monday to Sunday.
/// - `1mo`: One calendar month.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SeriesInterval {
    /// `1d`.
    #[serde(rename = "1d")]
    Day,
    /// `1w`.
    #[serde(rename = "1w")]
    Week,
    /// `1mo`.
    #[serde(rename = "1mo")]
    Month,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A sport.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Sport {
    /// `basketball`.
    #[serde(rename = "basketball")]
    Basketball,
    /// `football`.
    #[serde(rename = "football")]
    Football,
    /// `baseball`.
    #[serde(rename = "baseball")]
    Baseball,
    /// `hockey`.
    #[serde(rename = "hockey")]
    Hockey,
    /// `soccer`.
    #[serde(rename = "soccer")]
    Soccer,
    /// `australian_football`.
    #[serde(rename = "australian_football")]
    AustralianFootball,
    /// `rugby_league`.
    #[serde(rename = "rugby_league")]
    RugbyLeague,
    /// `lacrosse`.
    #[serde(rename = "lacrosse")]
    Lacrosse,
    /// `tennis`.
    #[serde(rename = "tennis")]
    Tennis,
    /// `golf`.
    #[serde(rename = "golf")]
    Golf,
    /// `mma`.
    #[serde(rename = "mma")]
    Mma,
    /// `racing`.
    #[serde(rename = "racing")]
    Racing,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// An athlete at the time asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsAthlete {
    /// The athlete's name.
    pub name: String,
    /// The team the athlete is on. `null` when none is held, and in an individual sport.
    pub team: Option<EntityRef>,
    /// The position, such as `G`. `null` when unknown.
    pub position: Option<String>,
    /// The jersey number as written. `null` when unknown.
    pub jersey: Option<String>,
    /// The athlete's injury note at the time asked. Left out when none.
    pub injury: Option<SportsInjury>,
    /// The athlete's season lines held at the time asked, newest season first: one per stat group
    /// and team, split by team after a trade. Left out when none.
    #[serde(default)]
    pub seasons: Vec<SportsAthleteSeason>,
    /// The athlete's box-score lines in the `from`/`to` the URL asked for. `null` without them.
    pub box_scores: Option<SportsAthleteLines>,
    /// An individual sport's athlete's events in the `from`/`to` the URL asked for; without them,
    /// or when a range holding the day asked has none, its last three started by the time asked
    /// and its next scheduled one. `null` when it has none within a year, and in a team sport.
    pub events: Option<SportsGames>,
}

/// One athlete's statistics in one game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsAthleteLine {
    /// The game page's URL.
    pub game_id: String,
    /// The game's scoreboard date.
    pub date: NaiveDate,
    /// The team the athlete played for.
    pub team: EntityRef,
    /// The line, as in the game's box score.
    #[serde(default)]
    pub stats: Vec<SportsStat>,
}

/// An athlete's box-score lines over a date range, oldest first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsAthleteLines {
    /// The lines. Empty on a range the athlete did not play in.
    #[serde(default)]
    pub lines: Vec<SportsAthleteLine>,
}

/// One athlete's headline statistics for one season, stat group and team.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsAthleteSeason {
    /// The season.
    pub season: SportsSeason,
    /// The team the figures are for. `null` for the athlete's total over every team of the season.
    pub team: Option<EntityRef>,
    /// The league's stat group, such as `averages`, `totals`, `passing` or `goaltender`.
    pub group: String,
    /// The headline statistics of the group, as the league's season table lists them.
    #[serde(default)]
    pub stats: Vec<SportsStat>,
    /// The date these figures were published: a finished season's last game, or the latest update for the
    /// season in progress. `null` when unknown.
    pub as_of: Option<NaiveDate>,
}

/// One athlete's statistics in a game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsBoxLine {
    /// The athlete's team.
    pub team: EntityRef,
    /// The athlete.
    pub athlete: EntityRef,
    /// The statistics group. `null` when the sport has none.
    pub group: Option<SportsStatGroup>,
    /// The line. Empty for a player who did not play.
    #[serde(default)]
    pub stats: Vec<SportsStat>,
}

/// One athlete of an individual event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsEntrant {
    /// The athlete; `id` is `null` for a doubles pair.
    pub athlete: EntityRef,
    /// The finishing place once final: 1 for the winner; a race's classified position; a golfer's
    /// place, shared on a tie. `null` where the sport does not rank.
    pub place: Option<u64>,
    /// A golfer's score to par: `-25`, or `0` for even. `null` outside stroke play.
    pub to_par: Option<i64>,
    /// Each period's score: a tennis set's games, a golf round to par. `null` for a period not played.
    #[serde(default)]
    pub periods: Vec<Option<f64>>,
    /// Whether the athlete won. `null` until the event is final.
    pub winner: Option<bool>,
}

/// A game as it stood at the time asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsGame {
    /// The game's page URL, `https://world.epochal.com/sports/<league>/games/<game>`.
    pub id: String,
    /// The scoreboard date.
    pub date: NaiveDate,
    /// Whether the game is in the preseason, the regular season or the postseason. `null` for a
    /// league that does not have one, such as soccer.
    pub season_type: Option<SportsSeasonType>,
    /// When the game starts. `null` when the time is not set.
    pub start: Option<DateTime<Utc>>,
    /// Where the game stands at the time asked.
    pub status: SportsGameStatus,
    /// The clock or result, such as `8:27 - 1st Quarter` or `Final/OT`. `null` when none.
    pub status_detail: Option<String>,
    /// The venue as captured. `null` when unknown.
    pub venue: Option<String>,
    /// Notes such as `World Series - Game 4`.
    #[serde(default)]
    pub notes: Vec<String>,
    /// Whether the game is at a neutral site. `null` when unknown.
    pub neutral_site: Option<bool>,
    /// Both sides, home first. Empty in an individual sport.
    #[serde(default)]
    pub sides: Vec<SportsSide>,
    /// The athletes of an individual event, best placed first. Empty in a team sport.
    #[serde(default)]
    pub entrants: Vec<SportsEntrant>,
    /// The last period played (a set, round or lap) of an individual event. `null` in a team sport
    /// or before play.
    pub period: Option<u64>,
    /// How a bout ended, such as `KO/TKO: Punches`. `null` outside combat sports or before the result.
    pub method: Option<String>,
    /// The tournament, Grand Prix or fight card of an individual event. `null` in a team sport.
    pub name: Option<String>,
    /// The last scheduled day of an event over several days; `date` is its first. `null` otherwise.
    pub end_date: Option<NaiveDate>,
    /// The season the game belongs to.
    pub season: SportsSeason,
    /// Each side's score in each period. Empty before play.
    #[serde(default)]
    pub periods: Vec<SportsPeriodScores>,
    /// Per-athlete statistics, by team, group, then order of play. Empty until available.
    #[serde(default)]
    pub box_score: Vec<SportsBoxLine>,
    /// Goals, cards and other key moments, in order. Empty where there are none.
    #[serde(default)]
    pub key_events: Vec<SportsKeyEvent>,
}

/// Where a game stands.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsGameStatus {
    /// `scheduled`.
    #[serde(rename = "scheduled")]
    Scheduled,
    /// `in_progress`.
    #[serde(rename = "in_progress")]
    InProgress,
    /// `final`.
    #[serde(rename = "final")]
    Final,
    /// `postponed`.
    #[serde(rename = "postponed")]
    Postponed,
    /// `canceled`.
    #[serde(rename = "canceled")]
    Canceled,
    /// `suspended`.
    #[serde(rename = "suspended")]
    Suspended,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A game in a list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsGameSummary {
    /// The game's page URL, `https://world.epochal.com/sports/<league>/games/<game>`.
    pub id: String,
    /// The scoreboard date.
    pub date: NaiveDate,
    /// Whether the game is in the preseason, the regular season or the postseason. `null` for a
    /// league that does not have one, such as soccer.
    pub season_type: Option<SportsSeasonType>,
    /// When the game starts. `null` when the time is not set.
    pub start: Option<DateTime<Utc>>,
    /// Where the game stands at the time asked.
    pub status: SportsGameStatus,
    /// The clock or result, such as `8:27 - 1st Quarter` or `Final/OT`. `null` when none.
    pub status_detail: Option<String>,
    /// The venue as captured. `null` when unknown.
    pub venue: Option<String>,
    /// Notes such as `World Series - Game 4`.
    #[serde(default)]
    pub notes: Vec<String>,
    /// Whether the game is at a neutral site. `null` when unknown.
    pub neutral_site: Option<bool>,
    /// Both sides, home first. Empty in an individual sport.
    #[serde(default)]
    pub sides: Vec<SportsSide>,
    /// The athletes of an individual event, best placed first. Empty in a team sport.
    #[serde(default)]
    pub entrants: Vec<SportsEntrant>,
    /// The last period played (a set, round or lap) of an individual event. `null` in a team sport
    /// or before play.
    pub period: Option<u64>,
    /// How a bout ended, such as `KO/TKO: Punches`. `null` outside combat sports or before the result.
    pub method: Option<String>,
    /// The tournament, Grand Prix or fight card of an individual event. `null` in a team sport.
    pub name: Option<String>,
    /// The last scheduled day of an event over several days; `date` is its first. `null` otherwise.
    pub end_date: Option<NaiveDate>,
    /// The season the game belongs to. Absent in a payload stored before the field existed.
    pub season: Option<SportsSeason>,
}

/// The games of a scoreboard date range, oldest first, in dates of the league's local time zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsGames {
    /// The games, by start time. Empty on a range with none.
    #[serde(default)]
    pub games: Vec<SportsGameSummary>,
}

/// Whether a side plays at home.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsHomeAway {
    /// `home`.
    #[serde(rename = "home")]
    Home,
    /// `away`.
    #[serde(rename = "away")]
    Away,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A player's injury note as the league's injury report published it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsInjury {
    /// The player; `id` is `null` when the athlete has no page.
    pub athlete: EntityRef,
    /// The position, such as `G`. `null` when unknown.
    pub position: Option<String>,
    /// The status as published, such as `Out`, `Day-To-Day` or `Questionable`.
    pub status: String,
    /// The injury, such as `Knee`. `null` when none is given.
    pub injury: Option<String>,
    /// The side, such as `Left`. `null` when none is given.
    pub side: Option<String>,
    /// The detail, such as `Sprain`. `null` when none is given.
    pub detail: Option<String>,
    /// The expected return date as published, which may be after the time asked. `null` when none.
    pub expected_return: Option<NaiveDate>,
    /// The report's short comment. `null` when none.
    pub comment: Option<String>,
}

/// A goal, a card or another key moment of a game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsKeyEvent {
    /// What happened.
    pub kind: SportsKeyEventKind,
    /// The moment as it is worded in the game, such as `Goal - Header`.
    pub label: String,
    /// The game clock, such as `45'+2'`. `null` when none.
    pub clock: Option<String>,
    /// The team it concerns. `null` when none.
    pub team: Option<EntityRef>,
    /// The athletes involved, in order of involvement: the scorer, then the assist, for a goal.
    #[serde(default)]
    pub athletes: Vec<EntityRef>,
    /// Whether the moment scored.
    pub scoring: bool,
    /// Whether it was an own goal.
    pub own_goal: bool,
    /// Whether it was a penalty kick.
    pub penalty_kick: bool,
    /// Whether it was in a shootout.
    pub shootout: bool,
    /// Whether it was a yellow card.
    pub yellow_card: bool,
    /// Whether it was a red card.
    pub red_card: bool,
}

/// What happened at a key moment of a game.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsKeyEventKind {
    /// `goal`.
    #[serde(rename = "goal")]
    Goal,
    /// `goal_header`.
    #[serde(rename = "goal_header")]
    GoalHeader,
    /// `goal_volley`.
    #[serde(rename = "goal_volley")]
    GoalVolley,
    /// `goal_free_kick`.
    #[serde(rename = "goal_free_kick")]
    GoalFreeKick,
    /// `own_goal`.
    #[serde(rename = "own_goal")]
    OwnGoal,
    /// `penalty_scored`.
    #[serde(rename = "penalty_scored")]
    PenaltyScored,
    /// `penalty_saved`.
    #[serde(rename = "penalty_saved")]
    PenaltySaved,
    /// `penalty_missed`.
    #[serde(rename = "penalty_missed")]
    PenaltyMissed,
    /// `penalty_hit_woodwork`.
    #[serde(rename = "penalty_hit_woodwork")]
    PenaltyHitWoodwork,
    /// `yellow_card`.
    #[serde(rename = "yellow_card")]
    YellowCard,
    /// `red_card`.
    #[serde(rename = "red_card")]
    RedCard,
    /// `substitution`.
    #[serde(rename = "substitution")]
    Substitution,
    /// `kickoff`.
    #[serde(rename = "kickoff")]
    Kickoff,
    /// `halftime`.
    #[serde(rename = "halftime")]
    Halftime,
    /// `start_2nd_half`.
    #[serde(rename = "start_2nd_half")]
    Start2ndHalf,
    /// `end_regular_time`.
    #[serde(rename = "end_regular_time")]
    EndRegularTime,
    /// `end_match`.
    #[serde(rename = "end_match")]
    EndMatch,
    /// `start_shootout`.
    #[serde(rename = "start_shootout")]
    StartShootout,
    /// `start_delay`.
    #[serde(rename = "start_delay")]
    StartDelay,
    /// `end_delay`.
    #[serde(rename = "end_delay")]
    EndDelay,
    /// `var_goal_awarded`.
    #[serde(rename = "var_goal_awarded")]
    VarGoalAwarded,
    /// `var_goal_not_awarded`.
    #[serde(rename = "var_goal_not_awarded")]
    VarGoalNotAwarded,
    /// `var_penalty_awarded`.
    #[serde(rename = "var_penalty_awarded")]
    VarPenaltyAwarded,
    /// `var_penalty_not_awarded`.
    #[serde(rename = "var_penalty_not_awarded")]
    VarPenaltyNotAwarded,
    /// `var_red_card_upgrade`.
    #[serde(rename = "var_red_card_upgrade")]
    VarRedCardUpgrade,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// One athlete's place in a statistic.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsLeader {
    /// The place, 1 for the leader.
    pub rank: u64,
    /// The athlete.
    pub athlete: EntityRef,
    /// The athlete's team at the time asked. `null` when the roster does not name one.
    pub team: Option<EntityRef>,
    /// The figure as a number. A percentage is on a 0 to 100 scale.
    pub value: Option<f64>,
    /// The figure as shown: a percentage ends in `%`, a whole total has no decimals, and any other
    /// figure is shown as is, such as `29.8`.
    pub text: String,
}

/// One statistic and the athletes who lead it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsLeaderStat {
    /// The statistic in snake_case, such as `points`, `home_runs` or `passing_yards`.
    pub stat: String,
    /// The leaders, best first, at most 25.
    #[serde(default)]
    pub leaders: Vec<SportsLeader>,
}

/// A season's statistical leaders, in the parts of the season they are listed for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsLeaders {
    /// The season of the leaders.
    pub season: SportsSeason,
    /// One group per part of the season, preseason first.
    #[serde(default)]
    pub groups: Vec<SportsLeadersGroup>,
}

/// The leaders of one part of a season.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsLeadersGroup {
    /// The part of the season. `null` for a league that does not have one, such as soccer.
    pub season_type: Option<SportsSeasonType>,
    /// Each statistic's leaders, by statistic name.
    #[serde(default)]
    pub stats: Vec<SportsLeaderStat>,
}

/// Which page of the league a response is; it says which of `game`, `team` and `athlete` is filled.
///
/// - `league`: The league itself.
/// - `game`: A `/games/<id>` page.
/// - `team`: A `/teams/<id>` page.
/// - `athlete`: An `/athletes/<id>` page.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsPage {
    /// `league`.
    #[serde(rename = "league")]
    League,
    /// `game`.
    #[serde(rename = "game")]
    Game,
    /// `team`.
    #[serde(rename = "team")]
    Team,
    /// `athlete`.
    #[serde(rename = "athlete")]
    Athlete,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// One side's score in each period.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsPeriodScores {
    /// The team.
    pub team: EntityRef,
    /// The score of each period so far, in order.
    #[serde(default)]
    pub scores: Vec<u64>,
}

/// What we hold for a sports league, as of the time asked. A game, team or athlete page is the
/// league with that page's block filled, and `page` says which. `games` and `standings` are `null`
/// unless the URL asks for them; a bare league URL carries the current standings and games.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsProperties {
    /// Which page this is.
    pub page: SportsPage,
    /// The league's name, such as `Premier League`.
    pub name: String,
    /// The sport.
    pub sport: Sport,
    /// ISO 3166-1 alpha-2 country code of the league. `null` for an international competition.
    pub country_code: Option<String>,
    /// The season in progress at the time asked, or the newest one before it. `null` when none.
    pub season: Option<SportsSeason>,
    /// The newest scoreboard date on or before the time asked with a game started by then, of the last seven game days. `null` when none.
    pub latest_game_day: Option<NaiveDate>,
    /// The first scoreboard date with a game still to play at the time asked. `null` when none.
    pub next_game_day: Option<NaiveDate>,
    /// The games of the `date` or `from`/`to` the URL asked for; on a bare league URL, those of
    /// `latest_game_day`. `null` otherwise.
    pub games: Option<SportsGames>,
    /// The table of the season the URL asked for, or the current one. `null` with `date` or a range.
    pub standings: Option<SportsStandings>,
    /// The season's statistical leaders, as of the time asked. The season is the one the URL
    /// asked for, or the current one. `null` when there are none, and with `date` or a range.
    pub leaders: Option<SportsLeaders>,
    /// The game of a `/games/<id>` page. `null` on every other page.
    pub game: Option<SportsGame>,
    /// The team of a `/teams/<id>` page. `null` on every other page.
    pub team: Option<SportsTeam>,
    /// The athlete of an `/athletes/<id>` page. `null` on every other page.
    pub athlete: Option<SportsAthlete>,
}

/// A team's line in the newest table at the time asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsRecord {
    /// The season of the table.
    pub season: SportsSeason,
    /// Games won. `null` when not known.
    pub wins: Option<u64>,
    /// Games lost. `null` when not known.
    pub losses: Option<u64>,
    /// The table's other columns.
    #[serde(default)]
    pub stats: Vec<SportsStat>,
    /// The table group the team sits in, such as a conference. Left out when the table has none.
    pub group: Option<String>,
    /// The team's place in its group (1 is first), by the table's rank. Left out when it has
    /// none.
    pub rank: Option<u64>,
    /// How many teams the group lists. Left out with `rank`.
    pub group_size: Option<u64>,
}

/// A player on a team's roster.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsRosterEntry {
    /// The player; `id` is `null` when the athlete has no page.
    pub athlete: EntityRef,
    /// The position, such as `G`. `null` when unknown.
    pub position: Option<String>,
    /// The jersey number as written (`00` differs from `0`). `null` when unknown.
    pub jersey: Option<String>,
    /// The player's roster status. `null` when unknown.
    pub status: Option<SportsRosterStatus>,
}

/// A player's roster status.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsRosterStatus {
    /// `active`.
    #[serde(rename = "active")]
    Active,
    /// `practice_squad`.
    #[serde(rename = "practice_squad")]
    PracticeSquad,
    /// `day_to_day`.
    #[serde(rename = "day_to_day")]
    DayToDay,
    /// `free_agent`.
    #[serde(rename = "free_agent")]
    FreeAgent,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A season, named by the year it starts in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsSeason {
    /// How the league writes the season: `2026-27` for one that spans years, `2026` for one that does not.
    pub label: String,
}

/// Which part of its season a game belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsSeasonType {
    /// `preseason`.
    #[serde(rename = "preseason")]
    Preseason,
    /// `regular`.
    #[serde(rename = "regular")]
    Regular,
    /// `postseason`.
    #[serde(rename = "postseason")]
    Postseason,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// One side of a game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsSide {
    /// The team.
    pub team: EntityRef,
    /// `null` at a neutral site or when not known.
    pub home_away: Option<SportsHomeAway>,
    /// The score at the time asked. `null` before play.
    pub score: Option<u64>,
    /// Whether the side won. `null` until the game is final.
    pub winner: Option<bool>,
    /// The score of each period so far, in order. Empty before play or when there are none.
    #[serde(default)]
    pub periods: Vec<u64>,
}

/// A season's table, in groups such as conferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsStandings {
    /// The season of the table.
    pub season: SportsSeason,
    /// The groups of the table. One group, named `null`, when the league has no split.
    #[serde(default)]
    pub groups: Vec<SportsStandingsGroup>,
}

/// A group of a table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsStandingsGroup {
    /// The group's name, such as `Western Conference` or `Driver Standings`. `null` when unnamed.
    pub name: Option<String>,
    /// The rows, by rank where the sport gives one, else by wins.
    #[serde(default)]
    pub rows: Vec<SportsStandingsRow>,
}

/// One team's or athlete's line in a table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsStandingsRow {
    /// The team. `null` on an athlete's row.
    pub team: Option<EntityRef>,
    /// The athlete of an individual sport's row, such as a Formula 1 driver. `null` on a team's row.
    pub athlete: Option<EntityRef>,
    /// Games won. `null` when not known.
    pub wins: Option<u64>,
    /// Games lost. `null` when not known.
    pub losses: Option<u64>,
    /// The table's other columns, such as `streak` or `points`.
    #[serde(default)]
    pub stats: Vec<SportsStat>,
}

/// One statistic: a table column or a box-score figure, named the same way in every sport.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsStat {
    /// The statistic, such as `field_goals_made` or `streak`.
    pub name: SportsStatName,
    /// The value as a number. `null` when the figure is not a number, such as `L1`, `19-4` or `-`.
    pub value: Option<f64>,
    /// The figure as shown, such as `+97`, `16:11`, `L1` or `19-4`. `null` only when there is
    /// none.
    pub text: Option<String>,
    /// The unit of `value`. `null` for a count or a unitless number.
    pub unit: Option<SportsStatUnit>,
}

/// A group of box-score statistics.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsStatGroup {
    /// `passing`.
    #[serde(rename = "passing")]
    Passing,
    /// `rushing`.
    #[serde(rename = "rushing")]
    Rushing,
    /// `receiving`.
    #[serde(rename = "receiving")]
    Receiving,
    /// `defensive`.
    #[serde(rename = "defensive")]
    Defensive,
    /// `fumbles`.
    #[serde(rename = "fumbles")]
    Fumbles,
    /// `interceptions`.
    #[serde(rename = "interceptions")]
    Interceptions,
    /// `kick_returns`.
    #[serde(rename = "kick_returns")]
    KickReturns,
    /// `punt_returns`.
    #[serde(rename = "punt_returns")]
    PuntReturns,
    /// `kicking`.
    #[serde(rename = "kicking")]
    Kicking,
    /// `punting`.
    #[serde(rename = "punting")]
    Punting,
    /// `batting`.
    #[serde(rename = "batting")]
    Batting,
    /// `pitching`.
    #[serde(rename = "pitching")]
    Pitching,
    /// `forwards`.
    #[serde(rename = "forwards")]
    Forwards,
    /// `defenses`.
    #[serde(rename = "defenses")]
    Defenses,
    /// `goalies`.
    #[serde(rename = "goalies")]
    Goalies,
    /// `general`.
    #[serde(rename = "general")]
    General,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A statistic's snake_case name, such as `field_goals_made` or `streak`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsStatName {
    /// `adj_qbr`.
    #[serde(rename = "adj_qbr")]
    AdjQbr,
    /// `advanced`.
    #[serde(rename = "advanced")]
    Advanced,
    /// `appearances`.
    #[serde(rename = "appearances")]
    Appearances,
    /// `assists`.
    #[serde(rename = "assists")]
    Assists,
    /// `at_bats`.
    #[serde(rename = "at_bats")]
    AtBats,
    /// `avg`.
    #[serde(rename = "avg")]
    Avg,
    /// `avg_points_against`.
    #[serde(rename = "avg_points_against")]
    AvgPointsAgainst,
    /// `avg_points_for`.
    #[serde(rename = "avg_points_for")]
    AvgPointsFor,
    /// `away`.
    #[serde(rename = "away")]
    Away,
    /// `behinds`.
    #[serde(rename = "behinds")]
    Behinds,
    /// `blocked_shots`.
    #[serde(rename = "blocked_shots")]
    BlockedShots,
    /// `blocks`.
    #[serde(rename = "blocks")]
    Blocks,
    /// `bonus_points`.
    #[serde(rename = "bonus_points")]
    BonusPoints,
    /// `bonus_points_losing`.
    #[serde(rename = "bonus_points_losing")]
    BonusPointsLosing,
    /// `bonus_points_try`.
    #[serde(rename = "bonus_points_try")]
    BonusPointsTry,
    /// `bounces`.
    #[serde(rename = "bounces")]
    Bounces,
    /// `centre_clearances`.
    #[serde(rename = "centre_clearances")]
    CentreClearances,
    /// `championship_pts`.
    #[serde(rename = "championship_pts")]
    ChampionshipPts,
    /// `clangers`.
    #[serde(rename = "clangers")]
    Clangers,
    /// `clean_breaks`.
    #[serde(rename = "clean_breaks")]
    CleanBreaks,
    /// `clincher`.
    #[serde(rename = "clincher")]
    Clincher,
    /// `completions`.
    #[serde(rename = "completions")]
    Completions,
    /// `contested_marks`.
    #[serde(rename = "contested_marks")]
    ContestedMarks,
    /// `contested_possessions`.
    #[serde(rename = "contested_possessions")]
    ContestedPossessions,
    /// `conversion_goals`.
    #[serde(rename = "conversion_goals")]
    ConversionGoals,
    /// `deductions`.
    #[serde(rename = "deductions")]
    Deductions,
    /// `defensive_rebounds`.
    #[serde(rename = "defensive_rebounds")]
    DefensiveRebounds,
    /// `defensive_touchdowns`.
    #[serde(rename = "defensive_touchdowns")]
    DefensiveTouchdowns,
    /// `differential`.
    #[serde(rename = "differential")]
    Differential,
    /// `disposal_efficiency`.
    #[serde(rename = "disposal_efficiency")]
    DisposalEfficiency,
    /// `disposals`.
    #[serde(rename = "disposals")]
    Disposals,
    /// `division_games_behind`.
    #[serde(rename = "division_games_behind")]
    DivisionGamesBehind,
    /// `division_losses`.
    #[serde(rename = "division_losses")]
    DivisionLosses,
    /// `division_percent`.
    #[serde(rename = "division_percent")]
    DivisionPercent,
    /// `division_record`.
    #[serde(rename = "division_record")]
    DivisionRecord,
    /// `division_tied`.
    #[serde(rename = "division_tied")]
    DivisionTied,
    /// `division_ties`.
    #[serde(rename = "division_ties")]
    DivisionTies,
    /// `division_win_percent`.
    #[serde(rename = "division_win_percent")]
    DivisionWinPercent,
    /// `division_wins`.
    #[serde(rename = "division_wins")]
    DivisionWins,
    /// `drop_goals_converted`.
    #[serde(rename = "drop_goals_converted")]
    DropGoalsConverted,
    /// `earned_runs`.
    #[serde(rename = "earned_runs")]
    EarnedRuns,
    /// `era`.
    #[serde(rename = "era")]
    Era,
    /// `even_strength_saves`.
    #[serde(rename = "even_strength_saves")]
    EvenStrengthSaves,
    /// `even_strength_time_on_ice`.
    #[serde(rename = "even_strength_time_on_ice")]
    EvenStrengthTimeOnIce,
    /// `extra_points_attempted`.
    #[serde(rename = "extra_points_attempted")]
    ExtraPointsAttempted,
    /// `extra_points_made`.
    #[serde(rename = "extra_points_made")]
    ExtraPointsMade,
    /// `faceoff_percent`.
    #[serde(rename = "faceoff_percent")]
    FaceoffPercent,
    /// `faceoffs_lost`.
    #[serde(rename = "faceoffs_lost")]
    FaceoffsLost,
    /// `faceoffs_won`.
    #[serde(rename = "faceoffs_won")]
    FaceoffsWon,
    /// `field_goal_pct`.
    #[serde(rename = "field_goal_pct")]
    FieldGoalPct,
    /// `field_goals_attempted`.
    #[serde(rename = "field_goals_attempted")]
    FieldGoalsAttempted,
    /// `field_goals_made`.
    #[serde(rename = "field_goals_made")]
    FieldGoalsMade,
    /// `form`.
    #[serde(rename = "form")]
    Form,
    /// `fouls`.
    #[serde(rename = "fouls")]
    Fouls,
    /// `fouls_committed`.
    #[serde(rename = "fouls_committed")]
    FoulsCommitted,
    /// `fouls_suffered`.
    #[serde(rename = "fouls_suffered")]
    FoulsSuffered,
    /// `free_throws_attempted`.
    #[serde(rename = "free_throws_attempted")]
    FreeThrowsAttempted,
    /// `free_throws_made`.
    #[serde(rename = "free_throws_made")]
    FreeThrowsMade,
    /// `frees_against`.
    #[serde(rename = "frees_against")]
    FreesAgainst,
    /// `frees_for`.
    #[serde(rename = "frees_for")]
    FreesFor,
    /// `fumbles`.
    #[serde(rename = "fumbles")]
    Fumbles,
    /// `fumbles_lost`.
    #[serde(rename = "fumbles_lost")]
    FumblesLost,
    /// `fumbles_recovered`.
    #[serde(rename = "fumbles_recovered")]
    FumblesRecovered,
    /// `games_ahead`.
    #[serde(rename = "games_ahead")]
    GamesAhead,
    /// `games_behind`.
    #[serde(rename = "games_behind")]
    GamesBehind,
    /// `games_bye`.
    #[serde(rename = "games_bye")]
    GamesBye,
    /// `games_drawn`.
    #[serde(rename = "games_drawn")]
    GamesDrawn,
    /// `games_lost`.
    #[serde(rename = "games_lost")]
    GamesLost,
    /// `games_played`.
    #[serde(rename = "games_played")]
    GamesPlayed,
    /// `games_won`.
    #[serde(rename = "games_won")]
    GamesWon,
    /// `giveaways`.
    #[serde(rename = "giveaways")]
    Giveaways,
    /// `goal_accuracy`.
    #[serde(rename = "goal_accuracy")]
    GoalAccuracy,
    /// `goal_assists`.
    #[serde(rename = "goal_assists")]
    GoalAssists,
    /// `goals`.
    #[serde(rename = "goals")]
    Goals,
    /// `goals_against`.
    #[serde(rename = "goals_against")]
    GoalsAgainst,
    /// `goals_conceded`.
    #[serde(rename = "goals_conceded")]
    GoalsConceded,
    /// `gross_avg_punt_yards`.
    #[serde(rename = "gross_avg_punt_yards")]
    GrossAvgPuntYards,
    /// `handballs`.
    #[serde(rename = "handballs")]
    Handballs,
    /// `hitouts`.
    #[serde(rename = "hitouts")]
    Hitouts,
    /// `hits`.
    #[serde(rename = "hits")]
    Hits,
    /// `home`.
    #[serde(rename = "home")]
    Home,
    /// `home_losses`.
    #[serde(rename = "home_losses")]
    HomeLosses,
    /// `home_runs`.
    #[serde(rename = "home_runs")]
    HomeRuns,
    /// `home_ties`.
    #[serde(rename = "home_ties")]
    HomeTies,
    /// `home_wins`.
    #[serde(rename = "home_wins")]
    HomeWins,
    /// `hurries`.
    #[serde(rename = "hurries")]
    Hurries,
    /// `innings`.
    #[serde(rename = "innings")]
    Innings,
    /// `inside_fifties`.
    #[serde(rename = "inside_fifties")]
    InsideFifties,
    /// `interception_touchdowns`.
    #[serde(rename = "interception_touchdowns")]
    InterceptionTouchdowns,
    /// `interception_yards`.
    #[serde(rename = "interception_yards")]
    InterceptionYards,
    /// `interceptions`.
    #[serde(rename = "interceptions")]
    Interceptions,
    /// `intradivision`.
    #[serde(rename = "intradivision")]
    Intradivision,
    /// `intraleague`.
    #[serde(rename = "intraleague")]
    Intraleague,
    /// `kick_return_touchdowns`.
    #[serde(rename = "kick_return_touchdowns")]
    KickReturnTouchdowns,
    /// `kick_return_yards`.
    #[serde(rename = "kick_return_yards")]
    KickReturnYards,
    /// `kick_returns`.
    #[serde(rename = "kick_returns")]
    KickReturns,
    /// `kicks`.
    #[serde(rename = "kicks")]
    Kicks,
    /// `last_ten_games`.
    #[serde(rename = "last_ten_games")]
    LastTenGames,
    /// `league_win_percent`.
    #[serde(rename = "league_win_percent")]
    LeagueWinPercent,
    /// `lineout_won_steal`.
    #[serde(rename = "lineout_won_steal")]
    LineoutWonSteal,
    /// `lineouts_won`.
    #[serde(rename = "lineouts_won")]
    LineoutsWon,
    /// `locked_div_rank`.
    #[serde(rename = "locked_div_rank")]
    LockedDivRank,
    /// `long_field_goal_made`.
    #[serde(rename = "long_field_goal_made")]
    LongFieldGoalMade,
    /// `long_kick_return`.
    #[serde(rename = "long_kick_return")]
    LongKickReturn,
    /// `long_punt`.
    #[serde(rename = "long_punt")]
    LongPunt,
    /// `long_punt_return`.
    #[serde(rename = "long_punt_return")]
    LongPuntReturn,
    /// `long_reception`.
    #[serde(rename = "long_reception")]
    LongReception,
    /// `long_rushing`.
    #[serde(rename = "long_rushing")]
    LongRushing,
    /// `losses`.
    #[serde(rename = "losses")]
    Losses,
    /// `magic_number_division`.
    #[serde(rename = "magic_number_division")]
    MagicNumberDivision,
    /// `magic_number_wildcard`.
    #[serde(rename = "magic_number_wildcard")]
    MagicNumberWildcard,
    /// `marks`.
    #[serde(rename = "marks")]
    Marks,
    /// `marks_inside_fifty`.
    #[serde(rename = "marks_inside_fifty")]
    MarksInsideFifty,
    /// `mauls_total`.
    #[serde(rename = "mauls_total")]
    MaulsTotal,
    /// `mauls_won`.
    #[serde(rename = "mauls_won")]
    MaulsWon,
    /// `metres`.
    #[serde(rename = "metres")]
    Metres,
    /// `minutes`.
    #[serde(rename = "minutes")]
    Minutes,
    /// `missed_tackles`.
    #[serde(rename = "missed_tackles")]
    MissedTackles,
    /// `offensive_rebounds`.
    #[serde(rename = "offensive_rebounds")]
    OffensiveRebounds,
    /// `offload`.
    #[serde(rename = "offload")]
    Offload,
    /// `offsides`.
    #[serde(rename = "offsides")]
    Offsides,
    /// `on_base_pct`.
    #[serde(rename = "on_base_pct")]
    OnBasePct,
    /// `one_percenters`.
    #[serde(rename = "one_percenters")]
    OnePercenters,
    /// `ot_losses`.
    #[serde(rename = "ot_losses")]
    OtLosses,
    /// `ot_wins`.
    #[serde(rename = "ot_wins")]
    OtWins,
    /// `overall`.
    #[serde(rename = "overall")]
    Overall,
    /// `overtime_losses`.
    #[serde(rename = "overtime_losses")]
    OvertimeLosses,
    /// `overtime_wins`.
    #[serde(rename = "overtime_wins")]
    OvertimeWins,
    /// `own_goals`.
    #[serde(rename = "own_goals")]
    OwnGoals,
    /// `passes`.
    #[serde(rename = "passes")]
    Passes,
    /// `passes_defended`.
    #[serde(rename = "passes_defended")]
    PassesDefended,
    /// `passing_attempts`.
    #[serde(rename = "passing_attempts")]
    PassingAttempts,
    /// `passing_touchdowns`.
    #[serde(rename = "passing_touchdowns")]
    PassingTouchdowns,
    /// `passing_yards`.
    #[serde(rename = "passing_yards")]
    PassingYards,
    /// `penalties`.
    #[serde(rename = "penalties")]
    Penalties,
    /// `penalties_conceded`.
    #[serde(rename = "penalties_conceded")]
    PenaltiesConceded,
    /// `penalty_goals`.
    #[serde(rename = "penalty_goals")]
    PenaltyGoals,
    /// `penalty_kill_pct`.
    #[serde(rename = "penalty_kill_pct")]
    PenaltyKillPct,
    /// `penalty_minutes`.
    #[serde(rename = "penalty_minutes")]
    PenaltyMinutes,
    /// `percentage`.
    #[serde(rename = "percentage")]
    Percentage,
    /// `pitches`.
    #[serde(rename = "pitches")]
    Pitches,
    /// `playoff_percent`.
    #[serde(rename = "playoff_percent")]
    PlayoffPercent,
    /// `playoff_seed`.
    #[serde(rename = "playoff_seed")]
    PlayoffSeed,
    /// `plus_minus`.
    #[serde(rename = "plus_minus")]
    PlusMinus,
    /// `point_differential`.
    #[serde(rename = "point_differential")]
    PointDifferential,
    /// `points`.
    #[serde(rename = "points")]
    Points,
    /// `points_against`.
    #[serde(rename = "points_against")]
    PointsAgainst,
    /// `points_diff`.
    #[serde(rename = "points_diff")]
    PointsDiff,
    /// `points_difference`.
    #[serde(rename = "points_difference")]
    PointsDifference,
    /// `points_for`.
    #[serde(rename = "points_for")]
    PointsFor,
    /// `possession`.
    #[serde(rename = "possession")]
    Possession,
    /// `power_play_goals`.
    #[serde(rename = "power_play_goals")]
    PowerPlayGoals,
    /// `power_play_opportunities`.
    #[serde(rename = "power_play_opportunities")]
    PowerPlayOpportunities,
    /// `power_play_pct`.
    #[serde(rename = "power_play_pct")]
    PowerPlayPct,
    /// `power_play_saves`.
    #[serde(rename = "power_play_saves")]
    PowerPlaySaves,
    /// `power_play_time_on_ice`.
    #[serde(rename = "power_play_time_on_ice")]
    PowerPlayTimeOnIce,
    /// `ppg`.
    #[serde(rename = "ppg")]
    Ppg,
    /// `punt_return_touchdowns`.
    #[serde(rename = "punt_return_touchdowns")]
    PuntReturnTouchdowns,
    /// `punt_return_yards`.
    #[serde(rename = "punt_return_yards")]
    PuntReturnYards,
    /// `punt_returns`.
    #[serde(rename = "punt_returns")]
    PuntReturns,
    /// `punt_yards`.
    #[serde(rename = "punt_yards")]
    PuntYards,
    /// `punts`.
    #[serde(rename = "punts")]
    Punts,
    /// `punts_inside_20`.
    #[serde(rename = "punts_inside_20")]
    PuntsInside20,
    /// `qb_hits`.
    #[serde(rename = "qb_hits")]
    QbHits,
    /// `qb_rating`.
    #[serde(rename = "qb_rating")]
    QbRating,
    /// `rank`.
    #[serde(rename = "rank")]
    Rank,
    /// `rank_change`.
    #[serde(rename = "rank_change")]
    RankChange,
    /// `rbis`.
    #[serde(rename = "rbis")]
    Rbis,
    /// `rebound_fifties`.
    #[serde(rename = "rebound_fifties")]
    ReboundFifties,
    /// `rebounds`.
    #[serde(rename = "rebounds")]
    Rebounds,
    /// `receiving_targets`.
    #[serde(rename = "receiving_targets")]
    ReceivingTargets,
    /// `receiving_touchdowns`.
    #[serde(rename = "receiving_touchdowns")]
    ReceivingTouchdowns,
    /// `receiving_yards`.
    #[serde(rename = "receiving_yards")]
    ReceivingYards,
    /// `receptions`.
    #[serde(rename = "receptions")]
    Receptions,
    /// `red_cards`.
    #[serde(rename = "red_cards")]
    RedCards,
    /// `reg_losses`.
    #[serde(rename = "reg_losses")]
    RegLosses,
    /// `reg_wins`.
    #[serde(rename = "reg_wins")]
    RegWins,
    /// `road`.
    #[serde(rename = "road")]
    Road,
    /// `road_losses`.
    #[serde(rename = "road_losses")]
    RoadLosses,
    /// `road_ties`.
    #[serde(rename = "road_ties")]
    RoadTies,
    /// `road_wins`.
    #[serde(rename = "road_wins")]
    RoadWins,
    /// `rot_losses`.
    #[serde(rename = "rot_losses")]
    RotLosses,
    /// `rot_wins`.
    #[serde(rename = "rot_wins")]
    RotWins,
    /// `rucks_total`.
    #[serde(rename = "rucks_total")]
    RucksTotal,
    /// `rucks_won`.
    #[serde(rename = "rucks_won")]
    RucksWon,
    /// `runs`.
    #[serde(rename = "runs")]
    Runs,
    /// `rushing_attempts`.
    #[serde(rename = "rushing_attempts")]
    RushingAttempts,
    /// `rushing_touchdowns`.
    #[serde(rename = "rushing_touchdowns")]
    RushingTouchdowns,
    /// `rushing_yards`.
    #[serde(rename = "rushing_yards")]
    RushingYards,
    /// `sack_yards_lost`.
    #[serde(rename = "sack_yards_lost")]
    SackYardsLost,
    /// `sacks`.
    #[serde(rename = "sacks")]
    Sacks,
    /// `save_pct`.
    #[serde(rename = "save_pct")]
    SavePct,
    /// `saves`.
    #[serde(rename = "saves")]
    Saves,
    /// `score_involvements`.
    #[serde(rename = "score_involvements")]
    ScoreInvolvements,
    /// `scrums_total`.
    #[serde(rename = "scrums_total")]
    ScrumsTotal,
    /// `scrums_won`.
    #[serde(rename = "scrums_won")]
    ScrumsWon,
    /// `shifts`.
    #[serde(rename = "shifts")]
    Shifts,
    /// `shootout_goals`.
    #[serde(rename = "shootout_goals")]
    ShootoutGoals,
    /// `shootout_losses`.
    #[serde(rename = "shootout_losses")]
    ShootoutLosses,
    /// `shootout_saves`.
    #[serde(rename = "shootout_saves")]
    ShootoutSaves,
    /// `shootout_shots_against`.
    #[serde(rename = "shootout_shots_against")]
    ShootoutShotsAgainst,
    /// `shootout_wins`.
    #[serde(rename = "shootout_wins")]
    ShootoutWins,
    /// `short_handed_saves`.
    #[serde(rename = "short_handed_saves")]
    ShortHandedSaves,
    /// `short_handed_time_on_ice`.
    #[serde(rename = "short_handed_time_on_ice")]
    ShortHandedTimeOnIce,
    /// `shots_against`.
    #[serde(rename = "shots_against")]
    ShotsAgainst,
    /// `shots_faced`.
    #[serde(rename = "shots_faced")]
    ShotsFaced,
    /// `shots_missed`.
    #[serde(rename = "shots_missed")]
    ShotsMissed,
    /// `shots_on_target`.
    #[serde(rename = "shots_on_target")]
    ShotsOnTarget,
    /// `shots_total`.
    #[serde(rename = "shots_total")]
    ShotsTotal,
    /// `slug_avg`.
    #[serde(rename = "slug_avg")]
    SlugAvg,
    /// `solo_tackles`.
    #[serde(rename = "solo_tackles")]
    SoloTackles,
    /// `steals`.
    #[serde(rename = "steals")]
    Steals,
    /// `stoppage_clearances`.
    #[serde(rename = "stoppage_clearances")]
    StoppageClearances,
    /// `streak`.
    #[serde(rename = "streak")]
    Streak,
    /// `strikeouts`.
    #[serde(rename = "strikeouts")]
    Strikeouts,
    /// `strikes`.
    #[serde(rename = "strikes")]
    Strikes,
    /// `sub_ins`.
    #[serde(rename = "sub_ins")]
    SubIns,
    /// `tackles`.
    #[serde(rename = "tackles")]
    Tackles,
    /// `tackles_for_loss`.
    #[serde(rename = "tackles_for_loss")]
    TacklesForLoss,
    /// `tackles_inside_fifty`.
    #[serde(rename = "tackles_inside_fifty")]
    TacklesInsideFifty,
    /// `takeaways`.
    #[serde(rename = "takeaways")]
    Takeaways,
    /// `territory`.
    #[serde(rename = "territory")]
    Territory,
    /// `three_point_field_goals_attempted`.
    #[serde(rename = "three_point_field_goals_attempted")]
    ThreePointFieldGoalsAttempted,
    /// `three_point_field_goals_made`.
    #[serde(rename = "three_point_field_goals_made")]
    ThreePointFieldGoalsMade,
    /// `ties`.
    #[serde(rename = "ties")]
    Ties,
    /// `time_on_ice`.
    #[serde(rename = "time_on_ice")]
    TimeOnIce,
    /// `times_short_handed`.
    #[serde(rename = "times_short_handed")]
    TimesShortHanded,
    /// `total_clearances`.
    #[serde(rename = "total_clearances")]
    TotalClearances,
    /// `total_goals`.
    #[serde(rename = "total_goals")]
    TotalGoals,
    /// `total_kicking_points`.
    #[serde(rename = "total_kicking_points")]
    TotalKickingPoints,
    /// `total_lineouts`.
    #[serde(rename = "total_lineouts")]
    TotalLineouts,
    /// `total_shots`.
    #[serde(rename = "total_shots")]
    TotalShots,
    /// `total_tackles`.
    #[serde(rename = "total_tackles")]
    TotalTackles,
    /// `touchbacks`.
    #[serde(rename = "touchbacks")]
    Touchbacks,
    /// `tries`.
    #[serde(rename = "tries")]
    Tries,
    /// `tries_against`.
    #[serde(rename = "tries_against")]
    TriesAgainst,
    /// `tries_difference`.
    #[serde(rename = "tries_difference")]
    TriesDifference,
    /// `tries_for`.
    #[serde(rename = "tries_for")]
    TriesFor,
    /// `try_assists`.
    #[serde(rename = "try_assists")]
    TryAssists,
    /// `turnover_knock_on`.
    #[serde(rename = "turnover_knock_on")]
    TurnoverKnockOn,
    /// `turnovers`.
    #[serde(rename = "turnovers")]
    Turnovers,
    /// `uncontested_marks`.
    #[serde(rename = "uncontested_marks")]
    UncontestedMarks,
    /// `uncontested_possessions`.
    #[serde(rename = "uncontested_possessions")]
    UncontestedPossessions,
    /// `vs_ap_top_25`.
    #[serde(rename = "vs_ap_top_25")]
    VsApTop25,
    /// `vs_conf`.
    #[serde(rename = "vs_conf")]
    VsConf,
    /// `vs_div`.
    #[serde(rename = "vs_div")]
    VsDiv,
    /// `vs_usa_ranked_teams`.
    #[serde(rename = "vs_usa_ranked_teams")]
    VsUsaRankedTeams,
    /// `walks`.
    #[serde(rename = "walks")]
    Walks,
    /// `wild_card_percent`.
    #[serde(rename = "wild_card_percent")]
    WildCardPercent,
    /// `win_percent`.
    #[serde(rename = "win_percent")]
    WinPercent,
    /// `wins`.
    #[serde(rename = "wins")]
    Wins,
    /// `yards_per_kick_return`.
    #[serde(rename = "yards_per_kick_return")]
    YardsPerKickReturn,
    /// `yards_per_pass_attempt`.
    #[serde(rename = "yards_per_pass_attempt")]
    YardsPerPassAttempt,
    /// `yards_per_punt_return`.
    #[serde(rename = "yards_per_punt_return")]
    YardsPerPuntReturn,
    /// `yards_per_reception`.
    #[serde(rename = "yards_per_reception")]
    YardsPerReception,
    /// `yards_per_rush_attempt`.
    #[serde(rename = "yards_per_rush_attempt")]
    YardsPerRushAttempt,
    /// `yellow_cards`.
    #[serde(rename = "yellow_cards")]
    YellowCards,
    /// `ytd_goals`.
    #[serde(rename = "ytd_goals")]
    YtdGoals,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// The unit of a statistic's value.
///
/// - `pct`: A percentage, 0 to 100.
/// - `ratio`: A fraction, 0 to 1.
/// - `innings`: Innings, a third for each out: `1.2` innings pitched is 1.667.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SportsStatUnit {
    /// `seconds`.
    #[serde(rename = "seconds")]
    Seconds,
    /// `minutes`.
    #[serde(rename = "minutes")]
    Minutes,
    /// `yards`.
    #[serde(rename = "yards")]
    Yards,
    /// `metres`.
    #[serde(rename = "metres")]
    Metres,
    /// `pct`.
    #[serde(rename = "pct")]
    Pct,
    /// `ratio`.
    #[serde(rename = "ratio")]
    Ratio,
    /// `innings`.
    #[serde(rename = "innings")]
    Innings,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A team at the time asked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SportsTeam {
    /// The team's name at the time asked.
    pub name: String,
    /// The team's abbreviation, such as `LAL`. `null` when unknown.
    pub abbreviation: Option<String>,
    /// The team's line in the newest table at the time asked. `null` when none.
    pub record: Option<SportsRecord>,
    /// The newest season's roster, by name. Empty when none is held.
    #[serde(default)]
    pub roster: Vec<SportsRosterEntry>,
    /// The players on the team's injury list at the time asked, by name. Left out when none.
    #[serde(default)]
    pub injuries: Vec<SportsInjury>,
    /// The team's games in the `from`/`to` the URL asked for; without them, or when a range holding
    /// the day asked has none, its last three started by the time asked and its next scheduled one.
    /// `null` when it has none within a year.
    pub games: Option<SportsGames>,
}

/// A cash dividend.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockDividend {
    /// The first session without the dividend.
    pub ex_date: NaiveDate,
    /// The cash amount per share, in the stock's currency.
    pub amount: f64,
    /// The payment date. `null` when unknown.
    pub pay_date: Option<NaiveDate>,
}

/// The identifiers of a listing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockIdentifiers {
    /// The ticker at the time asked. `null` for a pending stock with no proposed ticker.
    pub ticker: Option<String>,
}

/// The latest traded price during or around the session, with the time it applies to. It can lag
/// the time asked, more so for a stock that trades rarely.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockIntraday {
    /// The time `price` applies to, never later than the time asked.
    pub as_of: DateTime<Utc>,
    /// The part of the trading day `price` was traded in. `closed` when the time asked is outside
    /// trading hours, so `price` is the last trade of an earlier session.
    pub session: TradingSession,
    /// The latest price.
    pub price: f64,
    /// The close of the session before the one `price` belongs to. `null` without one.
    pub previous_close: Option<f64>,
    /// `price` minus `previous_close`; on a first session, minus `ipo_price`. `null` without either.
    pub change: Option<f64>,
    /// `change` as a percentage of `previous_close`, or of `ipo_price` on a first session.
    /// `null` without either.
    pub change_pct: Option<f64>,
    /// The highest price of the regular session so far, which can still rise. `null` before the
    /// first trade of the regular session.
    pub high: Option<f64>,
    /// The lowest price of the regular session so far, which can still fall. `null` before the
    /// first trade of the regular session.
    pub low: Option<f64>,
    /// Always `null`. `latest` carries a session's open and close.
    pub ohlc: Option<StockIntradayOhlc>,
    /// Always `null`. `latest` carries a session's volume.
    pub volume: Option<u64>,
    /// Always `null`.
    pub last_hour: Option<StockLastHour>,
    /// Always `[]`.
    #[serde(default)]
    pub five_minute: Vec<IntradayBar>,
}

/// The open, high, low and close of a session's intraday trading; no longer served.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockIntradayOhlc {
    /// The opening price.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The closing price.
    pub close: f64,
}

/// Trading in the last hour up to `as_of`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockLastHour {
    /// The close of each of the last five minutes, oldest first.
    #[serde(default)]
    pub recent: Vec<StockMinuteClose>,
}

/// The close of one minute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockMinuteClose {
    /// The start of the minute.
    pub time: DateTime<Utc>,
    /// The last price in the minute.
    pub close: f64,
}

/// An initial public offering registered with the SEC, as public at the time asked. Each fact
/// says when it became public; a fact not public yet is `null`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockOffering {
    /// The SEC file number of the registration, such as `333-299633`.
    pub registration: String,
    /// Where the offering stands.
    pub status: OfferingStatusFact,
    /// The exchange the shares are to list on, as the filing names it, such as
    /// `Nasdaq Global Select Market`. `null` until one is named.
    pub exchange: Option<OfferingTextFact>,
    /// The proposed ticker. `null` until one is named.
    pub ticker: Option<OfferingTextFact>,
    /// The newest price range per share. `null` until one is set.
    pub price_range: Option<OfferingRangeFact>,
    /// The expected first day of trading. `null` until one is given.
    pub expected_listing_date: Option<OfferingDateFact>,
    /// The price per share the offering was sold at. `null` until it is priced.
    pub offer_price: Option<OfferingPriceFact>,
    /// The registration's public filings, oldest first.
    #[serde(default)]
    pub filings: Vec<StockOfferingFiling>,
}

/// A public filing of an offering's registration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockOfferingFiling {
    /// The SEC accession number.
    pub accession: String,
    /// The SEC form type, such as `S-1`.
    pub form: String,
    /// When the SEC made it public.
    pub public_at: DateTime<Utc>,
}

/// Price rows over a range, daily or bucketed by `interval`, with the corporate actions inside it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPriceHistory {
    /// The basis of the bars.
    pub basis: PriceBasis,
    /// The first date asked for, inclusive.
    pub from: NaiveDate,
    /// The last date asked for, inclusive; the time asked when the URL names none.
    pub to: NaiveDate,
    /// The span of each row of `bars`: a session (`1d`), a calendar week (`1w`) or a calendar
    /// month (`1mo`). A range longer than 31 days can return weekly or monthly rows. `null` means
    /// `1d`.
    pub interval: Option<SeriesInterval>,
    /// One row per `interval` with a session, oldest first; at most 2,520 daily rows (ten years).
    #[serde(default)]
    pub bars: Vec<DailyBar>,
    /// Splits executed inside the range.
    #[serde(default)]
    pub splits: Vec<StockSplit>,
    /// Cash dividends with an ex-date inside the range.
    #[serde(default)]
    pub dividends: Vec<StockDividend>,
}

/// The session at or before the requested `date`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockPriceOnDate {
    /// The basis of `open`, `high`, `low`, `close` and `volume`.
    pub basis: PriceBasis,
    /// The `date` the URL asked for.
    pub requested_date: NaiveDate,
    /// The session answered: the last one at or before `requested_date`.
    pub date: NaiveDate,
    /// The opening price.
    pub open: f64,
    /// The highest price.
    pub high: f64,
    /// The lowest price.
    pub low: f64,
    /// The closing price.
    pub close: f64,
    /// Shares traded. `null` when it is not available.
    pub volume: Option<u64>,
    /// The close adjusted for splits visible at the time asked.
    pub close_split_adjusted: f64,
    /// The close adjusted for splits and dividends visible at the time asked.
    pub close_adjusted: f64,
}

/// A stock listing, followed across ticker changes, with its latest session, current quote, and
/// the price on a date or the price history the URL asks for. A company that has filed to list and
/// not yet traded is a stock too, carrying only its offering.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockProperties {
    /// The issuer's name for the listing, at the time asked.
    pub name: String,
    /// The kind of security. `null` when unknown.
    pub security_type: Option<SecurityType>,
    /// The listing's identifiers.
    pub identifiers: StockIdentifiers,
    /// The issuing company. `null` when it is not on record. Its `id` may be `null` even when the
    /// company has an organization page.
    pub issuer: Option<EntityRef>,
    /// The currency the stock trades in, such as `USD`. `null` when unknown.
    pub currency: Option<String>,
    /// The date the listing was delisted. `null` while it trades.
    pub delisted_on: Option<NaiveDate>,
    /// The most recent trading session at the time asked. `null` when there is none.
    pub latest: Option<StockSession>,
    /// The lowest and highest price of the 12 months to `latest.date`. `null` when there is none.
    pub range_52w: Option<PriceRange>,
    /// The latest traded price during or around the session, with the time it applies to. `null`
    /// when it is not available, and when the URL asks for `date` or `from`.
    pub intraday: Option<StockIntraday>,
    /// Prices across the most recent session, for drawing a chart. `null` when there are too few
    /// prices.
    pub chart: Option<PriceChart>,
    /// The session on or before the `date` the URL asks for. `null` without `date`.
    pub price_on_date: Option<StockPriceOnDate>,
    /// Prices for the `from` and `to` the URL asks for, daily or bucketed by `interval`, with the
    /// splits and dividends in that range. `null` without `from`.
    pub price_history: Option<StockPriceHistory>,
    /// The IPO registration on record, as public at the time asked. `null` when there is none.
    pub offering: Option<StockOffering>,
    /// The price per share the listing's initial public offering sold at. Absent when it is not
    /// known.
    pub ipo_price: Option<OfferingPriceFact>,
}

/// One daily trading session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSession {
    /// The session's date, US/Eastern.
    pub date: NaiveDate,
    /// The session's opening price. `null` until it is available; it can be revised once the
    /// official opening price is published.
    pub open: Option<f64>,
    /// The session's highest price.
    pub high: f64,
    /// The session's lowest price.
    pub low: f64,
    /// The session's closing price. `null` until it is available; it can be revised once the
    /// official closing price is published.
    pub close: Option<f64>,
    /// Shares traded in the session. `null` until it is available.
    pub volume: Option<u64>,
    /// `close` minus the previous session's close; on a first session, minus `ipo_price`. `null`
    /// without either.
    pub change: Option<f64>,
    /// `change` as a percentage of the previous session's close (of `ipo_price` on a first
    /// session): `-0.59` is -0.59 %. `null` without either.
    pub change_pct: Option<f64>,
    /// When regular trading ended for the session.
    pub closed_at: DateTime<Utc>,
}

/// A stock split.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockSplit {
    /// The first session at the new share count.
    pub execution_date: NaiveDate,
    /// New shares per old share: `10` for a 10-for-1 split, `0.5` for a 1-for-2 reverse split.
    pub ratio: f64,
}

/// A temperature in both units. The report's own unit is exact, and the other is converted and
/// rounded to 0.1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Temperature {
    /// Degrees Celsius.
    pub c: f64,
    /// Degrees Fahrenheit.
    pub f: f64,
}

/// The part of the trading day a price belongs to.
///
/// - `pre`: Before the regular session.
/// - `regular`: The regular session.
/// - `after`: After the regular session closes.
/// - `closed`: Outside trading hours.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TradingSession {
    /// `pre`.
    #[serde(rename = "pre")]
    Pre,
    /// `regular`.
    #[serde(rename = "regular")]
    Regular,
    /// `after`.
    #[serde(rename = "after")]
    After,
    /// `closed`.
    #[serde(rename = "closed")]
    Closed,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// The latest observation, or the model's estimate for a place with no station near it or whose
/// station has filed nothing in the last 3 hours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherCurrent {
    /// Observation time, or the time a model estimate is valid for.
    pub observed_at: DateTime<Utc>,
    /// Air temperature.
    pub temperature: Temperature,
    /// Whether the value is a model estimate, used when no station is near or none has filed in 3
    /// hours.
    pub model_estimate: bool,
    /// Relative humidity, in percent. `null` when the report lacks a temperature or dew point.
    pub humidity_pct: Option<f64>,
    /// The wind. `null` when the report has no wind group.
    pub wind: Option<Wind>,
    /// The weather or sky condition. `null` when the report has neither.
    pub condition: Option<Condition>,
}

/// One local day: `today`, `yesterday`, or a row of `days`. A row of `days` is a calendar week or
/// month when `days_interval` says so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherDay {
    /// The local date, or the first local date of a weekly or monthly row.
    pub date: NaiveDate,
    /// How final the row's observed figures are. `null` for a date after the instant.
    pub status: Option<WeatherStatus>,
    /// Whether the figures are a model estimate for a place with no station near it.
    pub model_estimate: bool,
    /// The highest temperature observed in the row.
    pub high: Option<Temperature>,
    /// The lowest temperature observed in the row.
    pub low: Option<Temperature>,
    /// The row's total precipitation.
    pub precipitation: Option<Precipitation>,
    /// The day's observations. Filled only for a `?date=` of a day up to the instant.
    pub hourly: Option<Vec<WeatherReading>>,
    /// The last local date of a weekly or monthly row; `date` is the first. `null` on a daily row.
    pub end_date: Option<NaiveDate>,
    /// The number of days reported in the row. `null` on a daily row.
    pub n_days: Option<u64>,
    /// Whether the row's calendar week or month is cut short by the range's `from` or `to` or by
    /// the instant. `null` on a daily row.
    pub partial: Option<bool>,
}

/// The forecast from the newest run published by the instant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherForecast {
    /// The initialization time of the run that `hourly` comes from.
    pub issued_at: DateTime<Utc>,
    /// The next 48 hours, every 3 hours.
    #[serde(default)]
    pub hourly: Vec<WeatherForecastStep>,
    /// Up to 15 local days from today, each from the newest run that covers it.
    #[serde(default)]
    pub daily: Vec<WeatherForecastDay>,
}

/// The forecast of one local day: a row of `forecast.daily`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherForecastDay {
    /// The local date.
    pub date: NaiveDate,
    /// Forecast high.
    pub high: Temperature,
    /// Forecast low.
    pub low: Temperature,
    /// Forecast precipitation.
    pub precipitation: Precipitation,
    /// The day's most significant weather condition.
    pub condition: Option<Condition>,
}

/// One forecast step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherForecastStep {
    /// The end of the step.
    pub time: DateTime<Utc>,
    /// Temperature at the end of the step.
    pub temperature: Temperature,
    /// Precipitation in the step.
    pub precipitation: Precipitation,
}

/// A place's weather at the instant. It holds the latest report, today's and yesterday's observed
/// figures, and the forecast, or the observed days of a date or range. Today is the local day of
/// the instant. The place is a city, a smaller town, or a landmark. A block is `null` when the
/// view doesn't ask for it or the place has no data for it. No block names the source of its
/// values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherProperties {
    /// The place's name.
    pub name: String,
    /// ISO 3166-1 alpha-2 country code.
    pub country_code: String,
    /// The first-level administrative area, such as a state. `null` when unknown.
    pub region: Option<String>,
    /// The place's coordinates, to two decimals.
    pub location: GeoPoint,
    /// The IANA time zone. Every local date in these properties is in it.
    pub timezone: String,
    /// The latest report. Filled in the default view, and for a `?date=` of today or a later day
    /// that a run covers.
    pub current: Option<WeatherCurrent>,
    /// Today so far. Filled in the default view only.
    pub today: Option<WeatherDay>,
    /// The local day before `today`. Filled in the default view only.
    pub yesterday: Option<WeatherDay>,
    /// The forecast from the newest run published by the instant. Filled in the default view, for a
    /// `?date=` of today or a later day that a run covers, and for a `?from=&to=` that ends after
    /// today, with `daily` cut to the range.
    pub forecast: Option<WeatherForecast>,
    /// The span of each row of `days`: a local day (`1d`), a calendar week (`1w`) or a calendar
    /// month (`1mo`). A `?from=&to=` longer than 31 days can return weekly or monthly rows. `null`
    /// means `1d`.
    pub days_interval: Option<SeriesInterval>,
    /// The days of `?date=` (one) or `?from=&to=` (each local day of the range up to today, or
    /// each week or month when `days_interval` says so), oldest first. `null` in the default view
    /// and for a range that starts after today.
    pub days: Option<Vec<WeatherDay>>,
}

/// One observation of a day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WeatherReading {
    /// Observation time.
    pub time: DateTime<Utc>,
    /// Air temperature.
    pub temperature: Temperature,
}

/// How final a day's observed figures are.
///
/// - `preliminary`: Issued during the day, before the figure is settled.
/// - `final`: The settled figure, or a correction of it.
/// - `not_reported`: No report is visible at the instant.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum WeatherStatus {
    /// `preliminary`.
    #[serde(rename = "preliminary")]
    Preliminary,
    /// `final`.
    #[serde(rename = "final")]
    Final,
    /// `not_reported`.
    #[serde(rename = "not_reported")]
    NotReported,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A day of the week. Values not listed may appear.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Weekday {
    /// `monday`.
    #[serde(rename = "monday")]
    Monday,
    /// `tuesday`.
    #[serde(rename = "tuesday")]
    Tuesday,
    /// `wednesday`.
    #[serde(rename = "wednesday")]
    Wednesday,
    /// `thursday`.
    #[serde(rename = "thursday")]
    Thursday,
    /// `friday`.
    #[serde(rename = "friday")]
    Friday,
    /// `saturday`.
    #[serde(rename = "saturday")]
    Saturday,
    /// `sunday`.
    #[serde(rename = "sunday")]
    Sunday,
    /// A value this version doesn't name, as sent.
    #[serde(untagged)]
    Other(String),
}

/// A wind's speed and direction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Wind {
    /// Sustained speed, km/h.
    pub speed_kmh: f64,
    /// Sustained speed, mph.
    pub speed_mph: f64,
    /// The direction the wind blows from, in degrees clockwise from north. `null` for a calm or
    /// variable wind.
    pub direction_deg: Option<u64>,
}

/// An entity's `properties`, read into the model its `type` names, from
/// [`Entity::typed`](super::web::Entity::typed). It holds `properties` only: `id`,
/// `kind`, `schema_version` and `updated_at` stay on the
/// [`Entity`](super::web::Entity). Fields this version doesn't model are left out;
/// `Entity::properties` keeps them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TypedEntity {
    /// `organization`, layout `1`: [`OrganizationProperties`].
    Organization(Box<OrganizationProperties>),
    /// `person`, layout `1`: [`PersonProperties`].
    Person(Box<PersonProperties>),
    /// `stock`, layout `1`: [`StockProperties`].
    Stock(Box<StockProperties>),
    /// `crypto`, layout `1`: [`CryptoProperties`].
    Crypto(Box<CryptoProperties>),
    /// `weather`, layout `1`: [`WeatherProperties`].
    Weather(Box<WeatherProperties>),
    /// `place`, layout `1`: [`PlaceProperties`].
    Place(Box<PlaceProperties>),
    /// `sports`, layout `1`: [`SportsProperties`].
    Sports(Box<SportsProperties>),
    /// A `type`, or a `schema_version` of one, that this version doesn't model, with
    /// its `properties` as sent.
    Unknown {
        /// The entity's `type`, as in [`Entity::kind`](super::web::Entity::kind).
        kind: String,
        /// The entity's `schema_version`. For a modeled `kind`, a layout this version
        /// wasn't generated from, older or newer.
        schema_version: u32,
        /// Its `properties`, as sent.
        properties: serde_json::Value,
    },
}

impl TypedEntity {
    pub(crate) fn read(
        kind: &str,
        schema_version: u32,
        properties: &serde_json::Value,
    ) -> Result<TypedEntity, serde_json::Error> {
        Ok(match (kind, schema_version) {
            ("organization", 1) => TypedEntity::Organization(boxed(properties)?),
            ("person", 1) => TypedEntity::Person(boxed(properties)?),
            ("stock", 1) => TypedEntity::Stock(boxed(properties)?),
            ("crypto", 1) => TypedEntity::Crypto(boxed(properties)?),
            ("weather", 1) => TypedEntity::Weather(boxed(properties)?),
            ("place", 1) => TypedEntity::Place(boxed(properties)?),
            ("sports", 1) => TypedEntity::Sports(boxed(properties)?),
            _ => TypedEntity::Unknown {
                kind: kind.to_owned(),
                schema_version,
                properties: properties.clone(),
            },
        })
    }
}

fn boxed<'de, T: Deserialize<'de>>(
    properties: &'de serde_json::Value,
) -> Result<Box<T>, serde_json::Error> {
    T::deserialize(properties).map(Box::new)
}
