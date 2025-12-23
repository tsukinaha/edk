use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsCapabilitiesFull {
    pub body: ClientCapabilities,
    pub params: PostSessionsCapabilitiesFullParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsCapabilitiesFullParams {
    #[doc = "Session Id"]
    #[serde(rename = "Id")]
    pub id: String,
}

impl Request for PostSessionsCapabilitiesFull {
    type Response = ();

    type Body = ClientCapabilities;

    type Params = PostSessionsCapabilitiesFullParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/Capabilities/Full";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
