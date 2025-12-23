use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdPlaybackinfo {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdPlaybackinfoParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdPlaybackinfoParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetItemsByIdPlaybackinfo {
    type Response = MediaInfoPlaybackInfoResponse;

    type Body = ();

    type Params = GetItemsByIdPlaybackinfoParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/PlaybackInfo";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
