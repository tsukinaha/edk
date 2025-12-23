use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPlaylistsByIdItems {
    pub id: String,
    pub params: PostPlaylistsByIdItemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPlaylistsByIdItemsParams {
    #[doc = "Item id, comma delimited"]
    #[serde(rename = "Ids")]
    pub ids: String,
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for PostPlaylistsByIdItems {
    type Response = ();

    type Body = ();

    type Params = PostPlaylistsByIdItemsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Playlists/{Id}/Items";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
