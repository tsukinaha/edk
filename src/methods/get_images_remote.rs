use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetImagesRemote {
    pub params: GetImagesRemoteParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetImagesRemoteParams {
    #[doc = "The image url"]
    #[serde(rename = "ImageUrl")]
    pub image_url: String,
}

impl Request for GetImagesRemote {
    type Response = ();

    type Body = ();

    type Params = GetImagesRemoteParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Images/Remote";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
