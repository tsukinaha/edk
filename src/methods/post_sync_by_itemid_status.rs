use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncByItemidStatus {
    pub item_id: String,
    pub body: SyncModelSyncedItemProgress,
}

impl Request for PostSyncByItemidStatus {
    type Response = ();

    type Body = SyncModelSyncedItemProgress;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sync/{ItemId}/Status";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{ItemId}", &self.item_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
