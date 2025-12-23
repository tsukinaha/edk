use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPlaylistsByIdItemsByItemidMoveByNewindex {
    #[doc = "ItemId"]
    pub item_id: i64,
    pub id: String,
    #[doc = "NewIndex"]
    pub new_index: i32,
}

impl Request for PostPlaylistsByIdItemsByItemidMoveByNewindex {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Playlists/{Id}/Items/{ItemId}/Move/{NewIndex}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{ItemId}", &self.item_id.to_string_or_empty())
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{NewIndex}", &self.new_index.to_string_or_empty());

        Cow::Owned(path)
    }
}
