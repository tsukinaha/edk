use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncItemsCancel {
    pub params: PostSyncItemsCancelParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncItemsCancelParams {
    #[doc = "ItemIds"]
    #[serde(rename = "ItemIds")]
    pub item_ids: String,
}

impl Request for PostSyncItemsCancel {
    type Response = ();

    type Body = ();

    type Params = PostSyncItemsCancelParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sync/Items/Cancel";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
