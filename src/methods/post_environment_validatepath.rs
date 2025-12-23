use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostEnvironmentValidatepath {
    pub body: ValidatePath,
    pub params: PostEnvironmentValidatepathParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostEnvironmentValidatepathParams {
    #[serde(rename = "Path")]
    pub path: String,
}

impl Request for PostEnvironmentValidatepath {
    type Response = ();

    type Body = ValidatePath;

    type Params = PostEnvironmentValidatepathParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Environment/ValidatePath";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
