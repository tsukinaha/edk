use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchSeries {
    pub body: ProvidersRemoteSearchQueryProvidersSeriesInfo,
}

impl Request for PostItemsRemotesearchSeries {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersSeriesInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Series";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
