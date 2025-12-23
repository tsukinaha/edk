use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchBoxset {
    pub body: ProvidersRemoteSearchQueryProvidersBoxSetInfo,
}

impl Request for PostItemsRemotesearchBoxset {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersBoxSetInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/BoxSet";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
