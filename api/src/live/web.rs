//! `POST /v1/{search,fetch}`: the live web — search results, or a page as markdown with its
//! metadata. They take and return the types shared with the time portal, from [`crate::web`].

use std::future::Future;
use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::Method;
use reqwest::header::CACHE_CONTROL;

use crate::client::with_json;
use crate::error::Error;
use crate::live::Live;
#[cfg(doc)]
use crate::web::PageStatus;
use crate::web::{FetchRequest, FetchResponse, SearchRequest, SearchResponse, Web};

const SEARCH: &str = "/search";
const FETCH: &str = "/fetch";

impl Live {
    /// Web search over the live web.
    pub async fn search(&self, request: &SearchRequest) -> Result<SearchResponse, Error> {
        let http = with_json(self.request(Method::POST, SEARCH), request)?;
        self.client.json(http).await
    }

    /// One page of the live web, as markdown with its metadata. A page that could not be read is
    /// `Ok`, with [`FetchResponse::status`] [`PageStatus::Error`].
    pub async fn fetch(&self, request: &FetchRequest) -> Result<FetchResponse, Error> {
        let mut http = with_json(self.request(Method::POST, FETCH), request)?;
        if let Some(max_age) = request.max_age {
            http = http.header(CACHE_CONTROL, cache_control(max_age)?);
        }
        self.client.json(http).await
    }
}

/// `Cache-Control` for `max_age`, which must be whole seconds.
fn cache_control(max_age: Duration) -> Result<String, Error> {
    if max_age.subsec_nanos() != 0 {
        return Err(Error::InvalidArgument(format!(
            "max_age {max_age:?} is not a whole number of seconds"
        )));
    }
    Ok(format!("max-age={}", max_age.as_secs()))
}

impl Web for Live {
    fn as_of(&self) -> Option<DateTime<Utc>> {
        None
    }

    fn search(
        &self,
        request: &SearchRequest,
    ) -> impl Future<Output = Result<SearchResponse, Error>> + Send {
        Live::search(self, request)
    }

    fn fetch(
        &self,
        request: &FetchRequest,
    ) -> impl Future<Output = Result<FetchResponse, Error>> + Send {
        Live::fetch(self, request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_age_is_whole_seconds() {
        assert_eq!(cache_control(Duration::ZERO).unwrap(), "max-age=0");
        assert_eq!(
            cache_control(Duration::from_secs(86_400)).unwrap(),
            "max-age=86400"
        );
        assert!(cache_control(Duration::from_millis(1500)).is_err());
    }
}
