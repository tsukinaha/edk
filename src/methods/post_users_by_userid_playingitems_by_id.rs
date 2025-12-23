use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayingitemsById {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostUsersByUseridPlayingitemsByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayingitemsByIdParams {
    #[doc = "The id of the MediaSource"]
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: String,
    #[doc = "Indicates if the client can seek"]
    #[serde(rename = "CanSeek")]
    pub can_seek: bool,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "PlayMethod")]
    pub play_method: String,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: String,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: String,
}

impl Request for PostUsersByUseridPlayingitemsById {
    type Response = ();

    type Body = ();

    type Params = PostUsersByUseridPlayingitemsByIdParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{UserId}/PlayingItems/{Id}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{UserId}", &self.user_id.to_string_or_empty())
            .replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
