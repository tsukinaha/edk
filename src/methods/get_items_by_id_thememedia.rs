use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThememedia {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdThememediaParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThememediaParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Determines whether or not parent items should be searched for theme media."]
    #[serde(rename = "InheritFromParent")]
    pub inherit_from_parent: bool,
}

impl Request for GetItemsByIdThememedia {
    type Response = AllThemeMediaResult;

    type Body = ();

    type Params = GetItemsByIdThememediaParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/ThemeMedia";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
