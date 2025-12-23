use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetConnectExchange {
    pub params: GetConnectExchangeParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetConnectExchangeParams {
    #[doc = "ConnectUserId"]
    #[serde(rename = "ConnectUserId")]
    pub connect_user_id: String,
}

impl Request for GetConnectExchange {
    type Response = ConnectConnectAuthenticationExchangeResult;

    type Body = ();

    type Params = GetConnectExchangeParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Connect/Exchange";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
