use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostAuthKeys {
    pub params: PostAuthKeysParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostAuthKeysParams {
    #[doc = "App"]
    #[serde(rename = "App")]
    pub app: String,
}

impl Request for PostAuthKeys {
    type Response = ();

    type Body = ();

    type Params = PostAuthKeysParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Auth/Keys";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
