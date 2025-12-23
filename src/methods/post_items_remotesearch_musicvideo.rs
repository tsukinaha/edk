use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchMusicvideo {
    pub body: ProvidersRemoteSearchQueryProvidersMusicVideoInfo,
}

impl Request for PostItemsRemotesearchMusicvideo {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersMusicVideoInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/MusicVideo";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
