use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostVideosMergeversions {
    pub params: PostVideosMergeversionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostVideosMergeversionsParams {
    #[doc = "Item id list. This allows multiple, comma delimited."]
    #[serde(rename = "Ids")]
    pub ids: String,
}

impl Request for PostVideosMergeversions {
    type Response = ();

    type Body = ();

    type Params = PostVideosMergeversionsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Videos/MergeVersions";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
