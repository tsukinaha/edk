use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvListingprovidersAvailable {}

impl Request for GetLivetvListingprovidersAvailable {
    type Response = Vec<LiveTvListingProviderTypeInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/ListingProviders/Available";
}
