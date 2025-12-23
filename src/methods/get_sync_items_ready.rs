use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncItemsReady {
    pub params: GetSyncItemsReadyParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncItemsReadyParams {
    #[doc = "TargetId"]
    #[serde(rename = "TargetId")]
    pub target_id: String,
}

impl Request for GetSyncItemsReady {
    type Response = Vec<SyncModelSyncedItem>;

    type Body = ();

    type Params = GetSyncItemsReadyParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Sync/Items/Ready";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
