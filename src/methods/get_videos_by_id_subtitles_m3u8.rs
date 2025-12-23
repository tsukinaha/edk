use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdSubtitlesM3u8 {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetVideosByIdSubtitlesM3u8Params,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdSubtitlesM3u8Params {
    #[doc = "The subtitle segment length"]
    #[serde(rename = "SubtitleSegmentLength")]
    pub subtitle_segment_length: i32,
    #[doc = "The subtitle segment format"]
    #[serde(rename = "ManifestSubtitles")]
    pub manifest_subtitles: String,
}

impl Request for GetVideosByIdSubtitlesM3u8 {
    type Response = ();

    type Body = ();

    type Params = GetVideosByIdSubtitlesM3u8Params;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Videos/{Id}/subtitles.m3u8";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
