use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeletePlaylistsByIdItems {
    pub id: String,
    pub params: DeletePlaylistsByIdItemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeletePlaylistsByIdItemsParams {
    #[serde(rename = "EntryIds")]
    pub entry_ids: String,
}

impl Request for DeletePlaylistsByIdItems {
    type Response = ();

    type Body = ();

    type Params = DeletePlaylistsByIdItemsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Playlists/{Id}/Items";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
