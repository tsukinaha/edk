use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdImagesByType {
    #[doc = "User Id"]
    pub id: String,
    #[doc = "Image Type"]
    pub r#type: String,
    pub params: PostUsersByIdImagesByTypeParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdImagesByTypeParams {
    #[doc = "Image Index"]
    #[serde(rename = "Index")]
    pub index: i32,
}

impl Request for PostUsersByIdImagesByType {
    type Response = ();

    type Body = ();

    type Params = PostUsersByIdImagesByTypeParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{Id}/Images/{Type}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Type}", &self.r#type.to_string_or_empty());

        Cow::Owned(path)
    }
}
