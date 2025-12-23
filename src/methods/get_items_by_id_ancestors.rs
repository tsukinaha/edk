use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdAncestors {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdAncestorsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdAncestorsParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetItemsByIdAncestors {
    type Response = Vec<BaseItemDto>;

    type Body = ();

    type Params = GetItemsByIdAncestorsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/Ancestors";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
