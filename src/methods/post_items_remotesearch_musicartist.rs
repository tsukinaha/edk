use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchMusicartist {
    pub body: ProvidersRemoteSearchQueryProvidersArtistInfo,
}

impl Request for PostItemsRemotesearchMusicartist {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersArtistInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/MusicArtist";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
