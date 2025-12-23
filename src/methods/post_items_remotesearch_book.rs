use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchBook {
    pub body: ProvidersRemoteSearchQueryProvidersBookInfo,
}

impl Request for PostItemsRemotesearchBook {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersBookInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Book";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
