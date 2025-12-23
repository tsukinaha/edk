use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdRefresh {
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostItemsByIdRefreshParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdRefreshParams {
    #[doc = "Indicates if the refresh should occur recursively."]
    #[serde(rename = "Recursive")]
    pub recursive: bool,
    #[doc = "Specifies the metadata refresh mode"]
    #[serde(rename = "MetadataRefreshMode")]
    pub metadata_refresh_mode: String,
    #[doc = "Specifies the image refresh mode"]
    #[serde(rename = "ImageRefreshMode")]
    pub image_refresh_mode: String,
    #[doc = "Determines if metadata should be replaced. Only applicable if mode is FullRefresh"]
    #[serde(rename = "ReplaceAllMetadata")]
    pub replace_all_metadata: bool,
    #[doc = "Determines if images should be replaced. Only applicable if mode is FullRefresh"]
    #[serde(rename = "ReplaceAllImages")]
    pub replace_all_images: bool,
}

impl Request for PostItemsByIdRefresh {
    type Response = ();

    type Body = ();

    type Params = PostItemsByIdRefreshParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/{Id}/Refresh";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
