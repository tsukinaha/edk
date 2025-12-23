use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvListingproviders {
    pub params: DeleteLivetvListingprovidersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteLivetvListingprovidersParams {
    #[doc = "Provider id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for DeleteLivetvListingproviders {
    type Response = ();

    type Body = ();

    type Params = DeleteLivetvListingprovidersParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/LiveTv/ListingProviders";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
