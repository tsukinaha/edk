use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncJobs {
    pub body: SyncModelSyncJobRequest,
}

impl Request for PostSyncJobs {
    type Response = SyncModelSyncJobCreationResult;

    type Body = SyncModelSyncJobRequest;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sync/Jobs";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
