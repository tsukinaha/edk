use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayingitemsByIdProgress {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostUsersByUseridPlayingitemsByIdProgressParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayingitemsByIdProgressParams {
    #[doc = "The id of the MediaSource"]
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: String,
    #[doc = "Optional. The current position, in ticks. 1 tick = 10000 ms"]
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[doc = "Indicates if the player is paused."]
    #[serde(rename = "IsPaused")]
    pub is_paused: bool,
    #[doc = "Indicates if the player is muted."]
    #[serde(rename = "IsMuted")]
    pub is_muted: bool,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[doc = "Scale of 0-100"]
    #[serde(rename = "VolumeLevel")]
    pub volume_level: Option<i32>,
    #[serde(rename = "PlayMethod")]
    pub play_method: String,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: String,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: String,
    #[serde(rename = "RepeatMode")]
    pub repeat_mode: String,
}

impl Request for PostUsersByUseridPlayingitemsByIdProgress {
    type Response = ();

    type Body = ();

    type Params = PostUsersByUseridPlayingitemsByIdProgressParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{UserId}/PlayingItems/{Id}/Progress";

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
