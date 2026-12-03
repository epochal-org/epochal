//! Web search and fetch, as both ways the API serves the web take and answer them: the live web,
//! [`Live`] from [`Client::live`], and the web held to a past instant, [`TimePortal`] from
//! [`Client::time_portal`]. [`Web`] is what the two share, for code that takes either.

use std::fmt;
use std::future::Future;
use std::ops::Not;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize, Serializer};

#[cfg(doc)]
use crate::client::Client;
use crate::entities::TypedEntity;
use crate::error::Error;
#[cfg(doc)]
use crate::live::Live;
#[cfg(doc)]
use crate::time_portal::TimePortal;

/// A web search: `POST /v1/search` with [`Live::search`], or held to a past instant with
/// [`TimePortal::search`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct SearchRequest {
    /// What to search the web for.
    pub query: String,
    /// The most results to return, 1 to 20. The server defaults to 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_results: Option<u32>,
    /// Only return pages from these sites, subdomains included.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub domains: Vec<String>,
    /// Never return pages from these sites, subdomains included.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exclude_domains: Vec<String>,
    /// Preferred result languages as BCP 47 tags, most preferred first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// Where your user is, so results are localized. Live search only: the time portal refuses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Only return pages published at or after this instant.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_instant"
    )]
    pub published_after: Option<DateTime<Utc>>,
    /// Only return pages published before this instant. Live search only: the time portal refuses
    /// it, as its as-of instant already bounds what it returns.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_instant"
    )]
    pub published_before: Option<DateTime<Utc>>,
    /// Only return pages in these categories; empty searches everything.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<Category>,
    /// Also return each page's full text in [`SearchResult::text`].
    #[serde(skip_serializing_if = "Not::not")]
    pub include_text: bool,
    /// Fields this version doesn't model, sent in the body as given; a key must not name a
    /// modeled field.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SearchRequest {
    /// A search for `query` with the server's defaults for everything else.
    pub fn new(query: impl Into<String>) -> Self {
        SearchRequest {
            query: query.into(),
            num_results: None,
            domains: Vec::new(),
            exclude_domains: Vec::new(),
            languages: Vec::new(),
            location: None,
            published_after: None,
            published_before: None,
            categories: Vec::new(),
            include_text: false,
            extra: serde_json::Map::new(),
        }
    }
}

/// Where the user a search is for is, from [`SearchRequest::location`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Location {
    /// A two-letter ISO 3166-1 country code, such as `US`.
    Country(String),
    /// A point in decimal degrees, optionally pinned to a country.
    Point {
        /// Degrees north, -90 to 90.
        latitude: f64,
        /// Degrees east, -180 to 180.
        longitude: f64,
        /// A two-letter ISO 3166-1 country code, such as `US`.
        #[serde(skip_serializing_if = "Option::is_none")]
        country: Option<String>,
    },
}

/// A kind of page a [`SearchRequest`] can be narrowed to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Category {
    /// News articles.
    News,
    /// SEC filings.
    Finance,
    /// Court opinions, statutes, regulations and sanctions.
    Legal,
    /// Academic articles.
    Publications,
    /// Company profiles.
    Companies,
    /// People profiles.
    People,
    /// Places.
    Maps,
    /// A category this version doesn't name, sent as given.
    #[serde(untagged)]
    Other(String),
}

/// A search bound in RFC 3339 UTC, at the precision given: rounding an exclusive bound would change
/// which pages it admits.
fn optional_instant<S: Serializer>(at: &Option<DateTime<Utc>>, s: S) -> Result<S::Ok, S::Error> {
    match at {
        Some(at) => s.serialize_str(&at.to_rfc3339_opts(SecondsFormat::AutoSi, true)),
        None => s.serialize_none(),
    }
}

/// The answer to a [`SearchRequest`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResponse {
    /// The instant the time portal held the search to; `None` from live search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Identifies the request in Epochal's logs; quote it when reporting a problem.
    pub request_id: String,
    /// Ranked results, best first.
    pub results: Vec<SearchResult>,
    /// Reserved; entities come on [`SearchResult::entity`].
    #[serde(default)]
    pub entities: Vec<Entity>,
}

/// One search result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchResult {
    /// The page's title.
    pub title: String,
    /// The page's canonical URL.
    pub url: String,
    /// A short passage from the page that matches the query.
    pub snippet: String,
    /// The page's extracted text, when [`SearchRequest::include_text`] was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// When the page was published, if known.
    #[serde(default)]
    pub published_at: Option<String>,
    /// The page's registrable domain, if known.
    #[serde(default)]
    pub domain: Option<String>,
    /// The page's language as a BCP 47 tag, if detected.
    #[serde(default)]
    pub language: Option<String>,
    /// The entity this `https://world.epochal.com/` result is the page of, as fetch returns it for
    /// `url`; `None` for every other result.
    #[serde(default)]
    pub entity: Option<Entity>,
}

/// A page read as markdown with its metadata: `POST /v1/fetch` with [`Live::fetch`], or as it
/// read at a past instant with [`TimePortal::fetch`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FetchRequest {
    /// The page to read: a full `http` or `https` URL.
    pub url: String,
    /// The most characters of content to return. The server defaults to 100,000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_characters: Option<u32>,
    /// How old a cached copy may be, in whole seconds; zero reads the page fresh. Unset, any
    /// cached copy may be served. Sent as `Cache-Control: max-age`. Live fetch only: the time
    /// portal reads an archive, and refuses it.
    #[serde(skip)]
    pub max_age: Option<Duration>,
    /// Fields this version doesn't model, sent in the body as given; a key must not name a
    /// modeled field.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FetchRequest {
    /// A fetch of `url` with the server's defaults for everything else.
    pub fn new(url: impl Into<String>) -> Self {
        FetchRequest {
            url: url.into(),
            max_characters: None,
            max_age: None,
            extra: serde_json::Map::new(),
        }
    }
}

/// The answer to a [`FetchRequest`]. A page that could not be read is still an answer, and is
/// billed: [`status`](Self::status) is [`PageStatus::Error`], [`page_error`](Self::page_error)
/// says why, and `content` is empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FetchResponse {
    /// The instant the time portal held the read to; `None` from live fetch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Identifies the request in Epochal's logs; quote it when reporting a problem.
    pub request_id: String,
    /// Whether the page was read.
    #[serde(default)]
    pub status: PageStatus,
    /// Why the page could not be read; `None` when it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_error: Option<PageError>,
    /// Identifies the exact stored version served, if known.
    #[serde(default)]
    pub id: Option<String>,
    /// The URL as requested.
    pub url: String,
    /// The URL the content was read from, after redirects and normalization.
    pub final_url: String,
    /// The page's title.
    pub title: String,
    /// The page's own summary, from its metadata.
    #[serde(default)]
    pub description: Option<String>,
    /// The page's authors, comma-separated.
    #[serde(default)]
    pub author: Option<String>,
    /// When the page says it was first published.
    #[serde(default)]
    pub published_at: Option<String>,
    /// The page's language as a BCP 47 tag, if detected.
    #[serde(default)]
    pub language: Option<String>,
    /// The page's extracted text as markdown.
    pub content: String,
    /// Whether `max_characters` cut `content` short.
    pub truncated: bool,
    /// The entity this `https://world.epochal.com/` URL is the page of; `None` for ordinary pages.
    #[serde(default)]
    pub entity: Option<Entity>,
}

/// Whether a page was read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PageStatus {
    /// Read; `content` holds it.
    #[default]
    Success,
    /// Not read; the answer's `page_error` says why.
    Error,
    /// A status from a newer server.
    #[serde(other)]
    Unknown,
}

/// Why a page could not be read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PageError {
    /// The HTTP status the site answered with, the one reading the page yourself would get.
    /// `None` when no site answered: the host could not be reached, or, in the time portal, no
    /// copy is archived at the as-of instant.
    #[serde(default)]
    pub http_status_code: Option<u16>,
    /// A short reason, for people; branch on `http_status_code`.
    pub message: String,
}

/// The message, then the site's status when one answered: `Page not found. (HTTP 404)`.
impl fmt::Display for PageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        match self.http_status_code {
            Some(code) => write!(f, " (HTTP {code})"),
            None => Ok(()),
        }
    }
}

/// A company, person, place, crypto asset or city's weather, with the properties the API holds for
/// it. [`typed`](Self::typed) reads `properties` into the model of its type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Entity {
    /// Its stable URL, `https://world.epochal.com/<type>/<key>`.
    pub id: String,
    /// What it is, such as `organization`, `person`, `place`, `crypto` or `weather`; newer servers
    /// may name more.
    #[serde(rename = "type")]
    pub kind: String,
    /// The version of `properties`' layout for this `kind`.
    pub schema_version: u32,
    /// When `properties` were last refreshed.
    pub updated_at: String,
    /// Its properties, laid out as the API reference describes for `kind` and `schema_version`.
    pub properties: serde_json::Value,
}

impl Entity {
    /// `properties` read into the model of [`kind`](Self::kind) at layout
    /// [`schema_version`](Self::schema_version), or [`TypedEntity::Unknown`] for a type or
    /// layout this version doesn't model. Errs when they don't match the documented layout;
    /// Python's `Entity.typed` raises `DecodeError` instead.
    ///
    /// The result holds `properties` only: `id`, `kind`, `schema_version` and `updated_at` stay on
    /// `self`. Fields this version doesn't model are left out of it; `properties` keeps them.
    pub fn typed(&self) -> Result<TypedEntity, serde_json::Error> {
        TypedEntity::read(&self.kind, self.schema_version, &self.properties)
    }
}

/// Web search and fetch over either [`Live`] or [`TimePortal`], for code that takes either:
/// `async fn research(web: &impl Web)`. Each call is the type's own method of the same name;
/// [`TimePortal`] refuses the live-only fields.
pub trait Web {
    /// The instant answers are held to: `None` for the live web.
    fn as_of(&self) -> Option<DateTime<Utc>>;

    /// Web search; see [`Live::search`] and [`TimePortal::search`].
    fn search(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<SearchResponse, Error>> + Send;

    /// One page as markdown with its metadata; see [`Live::fetch`] and [`TimePortal::fetch`].
    fn fetch(
        &self,
        request: &FetchRequest,
    ) -> impl Future<Output = Result<FetchResponse, Error>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_location_is_a_country_code_or_a_point() {
        let json = |l: Location| serde_json::to_value(l).unwrap();
        assert_eq!(json(Location::Country("DE".into())), "DE");
        let point = Location::Point {
            latitude: 52.52,
            longitude: 13.405,
            country: None,
        };
        assert_eq!(
            json(point),
            serde_json::json!({"latitude": 52.52, "longitude": 13.405})
        );
    }
}
