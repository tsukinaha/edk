use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdRemoteimagesDownload {
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostItemsByIdRemoteimagesDownloadParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdRemoteimagesDownloadParams {
    #[doc = "The image type"]
    #[serde(rename = "Type")]
    pub r#type: String,
    #[doc = "The image provider"]
    #[serde(rename = "ProviderName")]
    pub provider_name: String,
    #[doc = "The image url"]
    #[serde(rename = "ImageUrl")]
    pub image_url: String,
}

impl Request for PostItemsByIdRemoteimagesDownload {
    type Response = ();

    type Body = ();

    type Params = PostItemsByIdRemoteimagesDownloadParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/{Id}/RemoteImages/Download";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
