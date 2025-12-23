use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchMusicalbum {
    pub body: ProvidersRemoteSearchQueryProvidersAlbumInfo,
}

impl Request for PostItemsRemotesearchMusicalbum {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersAlbumInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/MusicAlbum";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
