use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchMovie {
    pub body: ProvidersRemoteSearchQueryProvidersMovieInfo,
}

impl Request for PostItemsRemotesearchMovie {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersMovieInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Movie";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
