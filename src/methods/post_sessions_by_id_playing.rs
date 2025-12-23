use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdPlaying {
    #[doc = "Session Id"]
    pub id: String,
    pub body: PlayRequest,
    pub params: PostSessionsByIdPlayingParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdPlayingParams {
    #[doc = "The ids of the items to play, comma delimited"]
    #[serde(rename = "ItemIds")]
    pub item_ids: Vec<i64>,
    #[doc = "The starting position of the first item."]
    #[serde(rename = "StartPositionTicks")]
    pub start_position_ticks: Option<i64>,
    #[doc = "The type of play command to issue (PlayNow, PlayNext, PlayLast). Clients who have not yet implemented play next and play last may play now."]
    #[serde(rename = "PlayCommand")]
    pub play_command: String,
}

impl Request for PostSessionsByIdPlaying {
    type Response = ();

    type Body = PlayRequest;

    type Params = PostSessionsByIdPlayingParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/{Id}/Playing";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
