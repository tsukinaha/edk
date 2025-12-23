use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteSyncByTargetidItems {
    #[doc = "TargetId"]
    pub target_id: String,
}

impl Request for DeleteSyncByTargetidItems {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Sync/{TargetId}/Items";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{TargetId}", &self.target_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
