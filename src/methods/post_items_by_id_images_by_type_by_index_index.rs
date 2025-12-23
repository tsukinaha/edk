use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdImagesByTypeByIndexIndex {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "Image Type"]
    pub r#type: String,
    #[doc = "Image Index"]
    pub index: i32,
    pub params: PostItemsByIdImagesByTypeByIndexIndexParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdImagesByTypeByIndexIndexParams {
    #[doc = "The new image index"]
    #[serde(rename = "NewIndex")]
    pub new_index: i32,
}

impl Request for PostItemsByIdImagesByTypeByIndexIndex {
    type Response = ();

    type Body = ();

    type Params = PostItemsByIdImagesByTypeByIndexIndexParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/{Id}/Images/{Type}/{Index}/Index";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Type}", &self.r#type.to_string_or_empty())
            .replace("{Index}", &self.index.to_string_or_empty());

        Cow::Owned(path)
    }
}
