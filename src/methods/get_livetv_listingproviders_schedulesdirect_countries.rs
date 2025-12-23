use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvListingprovidersSchedulesdirectCountries {}

impl Request for GetLivetvListingprovidersSchedulesdirectCountries {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/ListingProviders/SchedulesDirect/Countries";
}
