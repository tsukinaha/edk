use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncTargets {
    pub params: GetSyncTargetsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncTargetsParams {
    #[doc = "UserId"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetSyncTargets {
    type Response = Vec<SyncSyncTarget>;

    type Body = ();

    type Params = GetSyncTargetsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Sync/Targets";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
