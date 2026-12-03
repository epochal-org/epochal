//! The live web against an in-process server that replies with the API reference's examples, the
//! time portal refusing what only the live web takes, and code over `Web` taking either.

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use common::spawn;
use epochal_api::chrono::{DateTime, Utc};
use epochal_api::web::{FetchRequest, Location, PageStatus, SearchRequest, Web};
use epochal_api::{Client, Error};
use serde_json::{Value, json};

const SEARCH_EXAMPLE: &str = r#"{"request_id": "7c2e5f0a", "results": [{"title": "Battery plant start pushed back to late 2027", "url": "https://news.example.com/energy/battery-plant-delay", "snippet": "The cell maker said commissioning would slip by three quarters…", "published_at": "2026-08-19T06:12:00Z", "domain": "example.com", "language": "en", "entity": null}], "entities": []}"#;

const FETCH_EXAMPLE: &str = r##"{"request_id": "7c2e5f0a", "status": "success", "id": "6b81feebde1a4821a125fb307894e7ad", "url": "https://news.example.com/energy/battery-plant-delay", "final_url": "https://news.example.com/energy/battery-plant-delay/", "title": "Battery plant start pushed back to late 2027", "description": "The cell maker said commissioning would slip.", "author": "Jane Doe", "published_at": "2026-08-19T06:12:00Z", "language": "en", "content": "# Battery plant start pushed back to late 2027\n\nThe cell maker said…", "truncated": true, "entity": null}"##;

/// A query or URL the fake answers without `as_of` even on a time-portal route.
const LIVE_SHAPED: &str = "https://example.com/live-shaped";

#[derive(Clone, Debug)]
struct Seen {
    path: String,
    accept_datetime: Option<String>,
    cache_control: Option<String>,
    body: Value,
}

type Log = Arc<Mutex<Vec<Seen>>>;

async fn handle(
    State(log): State<Log>,
    Path(op): Path<String>,
    uri: Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    let header = |name: &str| Some(headers.get(name)?.to_str().ok()?.to_owned());
    let as_of = header("accept-datetime");
    let live_shaped = body["query"] == LIVE_SHAPED || body["url"] == LIVE_SHAPED;
    log.lock().unwrap().push(Seen {
        path: uri.path().to_owned(),
        accept_datetime: as_of.clone(),
        cache_control: header("cache-control"),
        body,
    });
    let example = match op.as_str() {
        "search" => SEARCH_EXAMPLE,
        "fetch" => FETCH_EXAMPLE,
        _ => return axum::http::StatusCode::NOT_FOUND.into_response(),
    };
    let mut answer: Value = serde_json::from_str(example).unwrap();
    if let Some(as_of) = as_of.filter(|_| !live_shaped) {
        answer["as_of"] = as_of.into();
    }
    Json(answer).into_response()
}

async fn client() -> (Client, Log) {
    let log = Log::default();
    let app = Router::new()
        .route("/v1/{op}", post(handle))
        .route("/v1/time-portal/{op}", post(handle))
        .with_state(log.clone());
    let client = Client::builder()
        .with_api_key("good-key")
        .with_base_url(spawn(app).await)
        .build()
        .unwrap();
    (client, log)
}

fn only(log: &Log) -> Seen {
    let seen = log.lock().unwrap();
    assert_eq!(seen.len(), 1, "{seen:?}");
    seen[0].clone()
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

#[tokio::test]
async fn live_search_holds_to_no_instant_and_sends_its_own_fields() {
    let (client, log) = client().await;
    let mut req = SearchRequest::new("european battery gigafactory delays");
    req.location = Some(Location::Country("DE".into()));
    req.published_after = Some(instant("2026-01-01T00:00:00Z"));
    req.published_before = Some(instant("2026-09-01T12:00:00.5Z"));

    let found = client.live().search(&req).await.unwrap();

    let seen = only(&log);
    assert_eq!(seen.path, "/v1/search");
    assert_eq!(seen.accept_datetime, None);
    assert_eq!(
        seen.body,
        json!({
            "query": "european battery gigafactory delays",
            "location": "DE",
            "published_after": "2026-01-01T00:00:00Z",
            "published_before": "2026-09-01T12:00:00.500Z",
        })
    );
    assert_eq!(found.as_of, None);
    assert_eq!(found.request_id, "7c2e5f0a");
    assert_eq!(
        found.results[0].published_at.as_deref(),
        Some("2026-08-19T06:12:00Z")
    );
}

#[tokio::test]
async fn a_point_location_goes_out_as_coordinates() {
    let (client, log) = client().await;
    let mut req = SearchRequest::new("q");
    req.location = Some(Location::Point {
        latitude: 52.52,
        longitude: 13.405,
        country: Some("DE".into()),
    });

    client.live().search(&req).await.unwrap();

    assert_eq!(
        only(&log).body["location"],
        json!({"latitude": 52.52, "longitude": 13.405, "country": "DE"})
    );
}

#[tokio::test]
async fn live_fetch_asks_for_a_copy_no_older_than_max_age() {
    let (client, log) = client().await;
    let mut req = FetchRequest::new("https://news.example.com/energy/battery-plant-delay");
    req.max_characters = Some(2000);
    req.max_age = Some(Duration::ZERO);

    let page = client.live().fetch(&req).await.unwrap();

    let seen = only(&log);
    assert_eq!(seen.path, "/v1/fetch");
    assert_eq!(seen.accept_datetime, None);
    assert_eq!(seen.cache_control.as_deref(), Some("max-age=0"));
    assert_eq!(
        seen.body,
        json!({"url": "https://news.example.com/energy/battery-plant-delay", "max_characters": 2000})
    );
    assert_eq!(page.as_of, None);
    assert_eq!(page.status, PageStatus::Success);
    assert!(page.truncated);
}

#[tokio::test]
async fn without_max_age_any_cached_copy_will_do() {
    let (client, log) = client().await;

    client
        .live()
        .fetch(&FetchRequest::new("https://example.com/"))
        .await
        .unwrap();

    assert_eq!(only(&log).cache_control, None);
}

#[tokio::test]
async fn a_fractional_max_age_is_refused_before_sending() {
    let (client, log) = client().await;
    let mut req = FetchRequest::new("https://example.com/");
    req.max_age = Some(Duration::from_millis(1500));

    let err = client.live().fetch(&req).await.unwrap_err();

    assert!(matches!(err, Error::InvalidArgument(_)), "{err:?}");
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_time_portal_refuses_live_only_options_before_sending() {
    let (client, log) = client().await;
    let portal = client.time_portal(instant("2025-03-12T23:59:59Z"));
    let mut located = SearchRequest::new("q");
    located.location = Some(Location::Country("US".into()));
    let mut bounded = SearchRequest::new("q");
    bounded.published_before = Some(instant("2025-01-01T00:00:00Z"));
    let mut fresh = FetchRequest::new("https://example.com/");
    fresh.max_age = Some(Duration::from_secs(60));

    let errors = [
        portal.search(&located).await.map(|_| ()).unwrap_err(),
        portal.search(&bounded).await.map(|_| ()).unwrap_err(),
        portal.fetch(&fresh).await.map(|_| ()).unwrap_err(),
    ];

    for (err, field) in errors
        .iter()
        .zip(["location", "published_before", "max_age"])
    {
        assert!(
            matches!(err, Error::InvalidArgument(m) if m.starts_with(field)),
            "{err:?}"
        );
    }
    assert!(log.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_live_answer_on_a_time_portal_route_is_not_the_portals() {
    let (client, log) = client().await;
    let portal = client.time_portal(instant("2025-03-12T23:59:59Z"));

    let live = client.live().search(&SearchRequest::new(LIVE_SHAPED)).await;
    let errors = [
        portal
            .search(&SearchRequest::new(LIVE_SHAPED))
            .await
            .map(|_| ()),
        portal
            .fetch(&FetchRequest::new(LIVE_SHAPED))
            .await
            .map(|_| ()),
    ];

    assert!(live.is_ok(), "{live:?}");
    for err in errors {
        assert!(matches!(err, Err(Error::Decode(_))), "{err:?}");
    }
    assert_eq!(log.lock().unwrap().len(), 3);
}

/// Searches whichever web it is given, as code written once for both would.
async fn first_url(web: &impl Web) -> Result<(Option<DateTime<Utc>>, String), Error> {
    let found = web.search(&SearchRequest::new("q")).await?;
    Ok((web.as_of(), found.results[0].url.clone()))
}

#[tokio::test]
async fn code_over_web_takes_either_handle() {
    let (client, log) = client().await;
    let as_of = instant("2025-03-12T23:59:59Z");

    let live = first_url(&client.live()).await.unwrap();
    let held = first_url(&client.time_portal(as_of)).await.unwrap();

    assert_eq!(live.0, None);
    assert_eq!(held.0, Some(as_of));
    assert_eq!(live.1, held.1);
    let paths: Vec<_> = log.lock().unwrap().iter().map(|s| s.path.clone()).collect();
    assert_eq!(paths, ["/v1/search", "/v1/time-portal/search"]);
}
