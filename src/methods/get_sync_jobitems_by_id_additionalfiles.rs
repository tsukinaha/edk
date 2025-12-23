use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncJobitemsByIdAdditionalfiles {
    #[doc = "Id"]
    pub id: String,
    pub params: GetSyncJobitemsByIdAdditionalfilesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSyncJobitemsByIdAdditionalfilesParams {
    #[doc = "Name"]
    #[serde(rename = "Name")]
    pub name: String,
}

impl Request for GetSyncJobitemsByIdAdditionalfiles {
    type Response = ();

    type Body = ();

    type Params = GetSyncJobitemsByIdAdditionalfilesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Sync/JobItems/{Id}/AdditionalFiles";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
