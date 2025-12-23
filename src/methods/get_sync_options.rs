use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncOptions {
    pub params: GetSyncOptionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncOptionsParams {
    #[doc = "UserId"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "ItemIds"]
    #[serde(rename = "ItemIds")]
    pub item_ids: String,
    #[doc = "ParentId"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
    #[doc = "TargetId"]
    #[serde(rename = "TargetId")]
    pub target_id: String,
    #[doc = "Category"]
    #[serde(rename = "Category")]
    pub category: String,
}

impl Request for GetSyncOptions {
    type Response = SyncModelSyncDialogOptions;

    type Body = ();

    type Params = GetSyncOptionsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Sync/Options";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
