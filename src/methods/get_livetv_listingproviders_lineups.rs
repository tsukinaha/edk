use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvListingprovidersLineups {
    pub params: GetLivetvListingprovidersLineupsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvListingprovidersLineupsParams {
    #[doc = "Provider id"]
    #[serde(rename = "Id")]
    pub id: String,
    #[doc = "Provider Type"]
    #[serde(rename = "Type")]
    pub r#type: String,
    #[doc = "Location"]
    #[serde(rename = "Location")]
    pub location: String,
    #[doc = "Country"]
    #[serde(rename = "Country")]
    pub country: String,
}

impl Request for GetLivetvListingprovidersLineups {
    type Response = Vec<NameIdPair>;

    type Body = ();

    type Params = GetLivetvListingprovidersLineupsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/ListingProviders/Lineups";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
