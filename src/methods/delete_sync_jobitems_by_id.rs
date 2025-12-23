use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteSyncJobitemsById {
    #[doc = "Id"]
    pub id: String,
}

impl Request for DeleteSyncJobitemsById {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Sync/JobItems/{Id}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
