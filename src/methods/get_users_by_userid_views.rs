use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridViews {
    #[doc = "User Id"]
    pub user_id: String,
    pub params: GetUsersByUseridViewsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridViewsParams {
    #[doc = "Whether or not to include external views such as channels or live tv"]
    #[serde(rename = "IncludeExternalContent")]
    pub include_external_content: Option<bool>,
}

impl Request for GetUsersByUseridViews {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetUsersByUseridViewsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Users/{UserId}/Views";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
