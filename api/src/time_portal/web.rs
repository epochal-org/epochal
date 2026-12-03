//! `POST /v1/time-portal/{search,fetch}`: the web as it read at a past instant — search results,
//! a page as markdown, or the archived document itself. Search and fetch take and return the
//! types shared with the live web, re-exported here from [`crate::web`].

use std::future::Future;

use chrono::{DateTime, Utc};
use reqwest::Method;
use reqwest::header::{CONTENT_TYPE, HeaderMap};
use serde::Serialize;
use serde::de::Error as _;

pub use crate::web::{
    Category, Entity, FetchRequest, FetchResponse, PageError, PageStatus, SearchRequest,
    SearchResponse, SearchResult,
};

use crate::client::with_json;
use crate::error::{Error, transport};
use crate::time_portal::TimePortal;
use crate::web::Web;

const SEARCH: &str = "/search";
const FETCH: &str = "/fetch";
const MEMENTO_DATETIME: &str = "memento-datetime";
const FETCH_STATUS_CODE: &str = "x-fetch-status-code";
const FETCH_STATUS_MESSAGE: &str = "x-fetch-status-message";
/// The site's code when no site answered: unreachable, or no copy at the as-of instant.
const NO_SITE: u16 = 0;
/// The message when a server names no reason for an unread page.
const UNREAD_MESSAGE: &str = "The page could not be read.";
const PAGE_FORMAT: &str = "page";

/// A page as the document itself, from [`TimePortal::page`]. A page that could not be read is still
/// a document, and is billed: [`status`](Self::status) is [`PageStatus::Error`],
/// [`page_error`](Self::page_error) says why, and `body` is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Document {
    /// Whether the page was read, from `x-fetch-status-code`.
    pub status: PageStatus,
    /// Why the page could not be read, from `x-fetch-status-code` and `x-fetch-status-message`;
    /// `None` when it was.
    pub page_error: Option<PageError>,
    /// The document's media type, such as `text/html; charset=utf-8`, when the archive knows it.
    pub content_type: Option<String>,
    /// The instant the document was held to, from `Memento-Datetime`.
    pub memento_datetime: Option<String>,
    /// The document's bytes.
    pub body: Vec<u8>,
}

fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    Some(headers.get(name)?.to_str().ok()?.to_owned())
}

/// The page's outcome from its `x-fetch-status-*` headers. A server that sends none read it.
fn page_outcome(headers: &HeaderMap) -> (PageStatus, Option<PageError>) {
    let Some(code) = header(headers, FETCH_STATUS_CODE) else {
        return (PageStatus::Success, None);
    };
    let Ok(code) = code.trim().parse::<u16>() else {
        return (PageStatus::Unknown, None);
    };
    if (200..300).contains(&code) {
        return (PageStatus::Success, None);
    }
    let error = PageError {
        http_status_code: (code != NO_SITE).then_some(code),
        message: header(headers, FETCH_STATUS_MESSAGE).unwrap_or_else(|| UNREAD_MESSAGE.into()),
    };
    (PageStatus::Error, Some(error))
}

/// Refuses an option only the live web takes, before a request is sent.
fn live_only(name: &str, set: bool) -> Result<(), Error> {
    if set {
        return Err(Error::InvalidArgument(format!(
            "{name} is for the live web; the time portal does not take it"
        )));
    }
    Ok(())
}

/// An answer without the instant it was held to, such as a live one, is not the portal's: a
/// decode error, as before `as_of` was optional on the shared types.
fn require_as_of(as_of: &Option<String>) -> Result<(), Error> {
    match as_of {
        Some(_) => Ok(()),
        None => Err(Error::Decode(serde_json::Error::missing_field("as_of"))),
    }
}

#[derive(Serialize)]
struct PageRequest<'a> {
    url: &'a str,
    format: &'static str,
}

impl TimePortal {
    /// Web search as it would have answered at [`as_of`](Self::as_of). The live-only
    /// [`location`](SearchRequest::location) and
    /// [`published_before`](SearchRequest::published_before) are refused.
    pub async fn search(&self, request: &SearchRequest) -> Result<SearchResponse, Error> {
        live_only("location", request.location.is_some())?;
        live_only("published_before", request.published_before.is_some())?;
        let http = with_json(self.held(Method::POST, SEARCH), request)?;
        let answer: SearchResponse = self.client.json(http).await?;
        require_as_of(&answer.as_of)?;
        Ok(answer)
    }

    /// One page as it read at [`as_of`](Self::as_of), as markdown with its metadata. A page that
    /// could not be read is `Ok`, with [`FetchResponse::status`] [`PageStatus::Error`]. The
    /// live-only [`max_age`](FetchRequest::max_age) is refused.
    pub async fn fetch(&self, request: &FetchRequest) -> Result<FetchResponse, Error> {
        live_only("max_age", request.max_age.is_some())?;
        let http = with_json(self.held(Method::POST, FETCH), request)?;
        let answer: FetchResponse = self.client.json(http).await?;
        require_as_of(&answer.as_of)?;
        Ok(answer)
    }

    /// `url` as the document itself at `as_of` (`fetch` with `format: page`): the archived bytes,
    /// with nothing learned after `as_of` left in them. A page that could not be read is `Ok`,
    /// with [`Document::status`] [`PageStatus::Error`].
    pub async fn page(&self, url: &str) -> Result<Document, Error> {
        let body = PageRequest {
            url,
            format: PAGE_FORMAT,
        };
        let http = with_json(self.held(Method::POST, FETCH), &body)?;
        let resp = self.client.send(http).await?;
        let (status, page_error) = page_outcome(resp.headers());
        Ok(Document {
            status,
            page_error,
            content_type: header(resp.headers(), CONTENT_TYPE.as_str()),
            memento_datetime: header(resp.headers(), MEMENTO_DATETIME),
            body: resp.bytes().await.map_err(transport)?.into(),
        })
    }
}

impl Web for TimePortal {
    fn as_of(&self) -> Option<DateTime<Utc>> {
        Some(TimePortal::as_of(self))
    }

    fn search(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<SearchResponse, Error>> + Send {
        TimePortal::search(self, request)
    }

    fn fetch(
        &self,
        request: &FetchRequest,
    ) -> impl Future<Output = Result<FetchResponse, Error>> + Send {
        TimePortal::fetch(self, request)
    }
}
