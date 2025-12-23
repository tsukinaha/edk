use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThumbnailset {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdThumbnailsetParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThumbnailsetParams {
    #[serde(rename = "Width")]
    pub width: i32,
}

impl Request for GetItemsByIdThumbnailset {
    type Response = RokuMetadataApiThumbnailSetInfo;

    type Body = ();

    type Params = GetItemsByIdThumbnailsetParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/ThumbnailSet";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
