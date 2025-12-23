use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdRemoteimages {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdRemoteimagesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdRemoteimagesParams {
    #[doc = "The image type"]
    #[serde(rename = "Type")]
    pub r#type: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. The image provider to use"]
    #[serde(rename = "ProviderName")]
    pub provider_name: String,
    #[doc = "Optional."]
    #[serde(rename = "IncludeAllLanguages")]
    pub include_all_languages: bool,
}

impl Request for GetItemsByIdRemoteimages {
    type Response = RemoteImageResult;

    type Body = ();

    type Params = GetItemsByIdRemoteimagesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/RemoteImages";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
