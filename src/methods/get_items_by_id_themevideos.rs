use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThemevideos {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdThemevideosParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdThemevideosParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Determines whether or not parent items should be searched for theme media."]
    #[serde(rename = "InheritFromParent")]
    pub inherit_from_parent: bool,
}

impl Request for GetItemsByIdThemevideos {
    type Response = ThemeMediaResult;

    type Body = ();

    type Params = GetItemsByIdThemevideosParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/ThemeVideos";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
