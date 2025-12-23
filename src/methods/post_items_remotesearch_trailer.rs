use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchTrailer {
    pub body: ProvidersRemoteSearchQueryProvidersTrailerInfo,
}

impl Request for PostItemsRemotesearchTrailer {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersTrailerInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Trailer";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
