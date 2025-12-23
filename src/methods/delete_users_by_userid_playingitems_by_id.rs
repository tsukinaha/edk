use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteUsersByUseridPlayingitemsById {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: DeleteUsersByUseridPlayingitemsByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteUsersByUseridPlayingitemsByIdParams {
    #[doc = "The id of the MediaSource"]
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: String,
    #[doc = "The next media type that will play"]
    #[serde(rename = "NextMediaType")]
    pub next_media_type: String,
    #[doc = "Optional. The position, in ticks, where playback stopped. 1 tick = 10000 ms"]
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: String,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: String,
}

impl Request for DeleteUsersByUseridPlayingitemsById {
    type Response = ();

    type Body = ();

    type Params = DeleteUsersByUseridPlayingitemsByIdParams;

    const METHOD: Method = Method::DELETE;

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
