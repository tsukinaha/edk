use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSyncOfflineactions {
    pub body: Vec<UsersUserAction>,
}

impl Request for PostSyncOfflineactions {
    type Response = ();

    type Body = Vec<UsersUserAction>;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sync/OfflineActions";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
