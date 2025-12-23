use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentNetworkshares {
    pub params: GetEnvironmentNetworksharesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentNetworksharesParams {
    #[serde(rename = "Path")]
    pub path: String,
}

impl Request for GetEnvironmentNetworkshares {
    type Response = Vec<IoFileSystemEntryInfo>;

    type Body = ();

    type Params = GetEnvironmentNetworksharesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Environment/NetworkShares";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
