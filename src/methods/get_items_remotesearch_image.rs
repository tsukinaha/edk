use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsRemotesearchImage {
    pub params: GetItemsRemotesearchImageParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsRemotesearchImageParams {
    #[doc = "The image url"]
    #[serde(rename = "ImageUrl")]
    pub image_url: String,
    #[serde(rename = "ProviderName")]
    pub provider_name: String,
}

impl Request for GetItemsRemotesearchImage {
    type Response = ();

    type Body = ();

    type Params = GetItemsRemotesearchImageParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/RemoteSearch/Image";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
