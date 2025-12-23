use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchGame {
    pub body: ProvidersRemoteSearchQueryProvidersGameInfo,
}

impl Request for PostItemsRemotesearchGame {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersGameInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Game";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
