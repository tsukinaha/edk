use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncData {
    pub body: SyncModelSyncDataRequest,
}

impl Request for PostSyncData {
    type Response = SyncModelSyncDataResponse;

    type Body = SyncModelSyncDataRequest;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sync/Data";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
