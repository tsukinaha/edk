use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteItemsByIdImagesByType {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "Image Type"]
    pub r#type: String,
    pub params: DeleteItemsByIdImagesByTypeParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteItemsByIdImagesByTypeParams {
    #[doc = "Image Index"]
    #[serde(rename = "Index")]
    pub index: i32,
}

impl Request for DeleteItemsByIdImagesByType {
    type Response = ();

    type Body = ();

    type Params = DeleteItemsByIdImagesByTypeParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Items/{Id}/Images/{Type}";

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
