use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdIndexBif {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetVideosByIdIndexBifParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdIndexBifParams {
    #[serde(rename = "Width")]
    pub width: i32,
}

impl Request for GetVideosByIdIndexBif {
    type Response = ();

    type Body = ();

    type Params = GetVideosByIdIndexBifParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Videos/{Id}/index.bif";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
