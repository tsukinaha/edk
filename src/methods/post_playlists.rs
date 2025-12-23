use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPlaylists {
    pub params: PostPlaylistsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPlaylistsParams {
    #[doc = "The name of the new playlist."]
    #[serde(rename = "Name")]
    pub name: String,
    #[doc = "Item Ids to add to the playlist"]
    #[serde(rename = "Ids")]
    pub ids: String,
    #[doc = "The playlist media type"]
    #[serde(rename = "MediaType")]
    pub media_type: String,
}

impl Request for PostPlaylists {
    type Response = PlaylistsPlaylistCreationResult;

    type Body = ();

    type Params = PostPlaylistsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Playlists";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
