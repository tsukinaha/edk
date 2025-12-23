use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdByMediasourceidSubtitlesByIndexByFormat {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "MediaSourceId"]
    pub media_source_id: String,
    #[doc = "The subtitle stream index"]
    pub index: i32,
    #[doc = "Format"]
    pub format: String,
    pub params: GetVideosByIdByMediasourceidSubtitlesByIndexByFormatParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdByMediasourceidSubtitlesByIndexByFormatParams {
    #[doc = "StartPositionTicks"]
    #[serde(rename = "StartPositionTicks")]
    pub start_position_ticks: i64,
    #[doc = "EndPositionTicks"]
    #[serde(rename = "EndPositionTicks")]
    pub end_position_ticks: Option<i64>,
    #[doc = "CopyTimestamps"]
    #[serde(rename = "CopyTimestamps")]
    pub copy_timestamps: bool,
}

impl Request for GetVideosByIdByMediasourceidSubtitlesByIndexByFormat {
    type Response = ();

    type Body = ();

    type Params = GetVideosByIdByMediasourceidSubtitlesByIndexByFormatParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Videos/{Id}/{MediaSourceId}/Subtitles/{Index}/Stream.{Format}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace(
                "{MediaSourceId}",
                &self.media_source_id.to_string_or_empty(),
            )
            .replace("{Index}", &self.index.to_string_or_empty())
            .replace("{Format}", &self.format.to_string_or_empty());

        Cow::Owned(path)
    }
}
