use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdViewing {
    #[doc = "Session Id"]
    pub id: String,
    pub params: PostSessionsByIdViewingParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdViewingParams {
    #[doc = "The type of item to browse to."]
    #[serde(rename = "ItemType")]
    pub item_type: String,
    #[doc = "The Id of the item."]
    #[serde(rename = "ItemId")]
    pub item_id: String,
    #[doc = "The name of the item."]
    #[serde(rename = "ItemName")]
    pub item_name: String,
}

impl Request for PostSessionsByIdViewing {
    type Response = ();

    type Body = ();

    type Params = PostSessionsByIdViewingParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/{Id}/Viewing";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
