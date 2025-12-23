use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSessions {
    pub params: GetSessionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSessionsParams {
    #[doc = "Optional. Filter by sessions that a given user is allowed to remote control."]
    #[serde(rename = "ControllableByUserId")]
    pub controllable_by_user_id: String,
    #[doc = "Optional. Filter by device id."]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
}

impl Request for GetSessions {
    type Response = Vec<SessionSessionInfo>;

    type Body = ();

    type Params = GetSessionsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Sessions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
