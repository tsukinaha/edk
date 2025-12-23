use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentParentpath {
    pub params: GetEnvironmentParentpathParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentParentpathParams {
    #[serde(rename = "Path")]
    pub path: String,
}

impl Request for GetEnvironmentParentpath {
    type Response = ();

    type Body = ();

    type Params = GetEnvironmentParentpathParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Environment/ParentPath";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
