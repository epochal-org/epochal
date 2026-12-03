//! `/v1`: the live web, as it is now. Every call is a method of [`Live`], from [`Client::live`]. Its
//! search and fetch take and return the same types as the time portal's, from
//! [`Client::time_portal`]; [`Web`](crate::web::Web) is what the two share.

use reqwest::{Method, RequestBuilder};

use crate::client::Client;

mod web;

const PREFIX: &str = "/v1";

/// The live web, from [`Client::live`]: search and fetch read the web as it is now. Cheap to
/// clone; it shares the client's connection pool.
#[derive(Clone, Debug)]
pub struct Live {
    client: Client,
}

impl Client {
    /// The live web: web search and web fetch as the web is now.
    pub fn live(&self) -> Live {
        Live {
            client: self.clone(),
        }
    }
}

impl Live {
    /// The client its calls go through.
    pub fn client(&self) -> &Client {
        &self.client
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client.request(method, &format!("{PREFIX}{path}"))
    }
}
