use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvListingproviders {
    pub body: LiveTvListingsProviderInfo,
}

impl Request for PostLivetvListingproviders {
    type Response = LiveTvListingsProviderInfo;

    type Body = LiveTvListingsProviderInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/ListingProviders";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
