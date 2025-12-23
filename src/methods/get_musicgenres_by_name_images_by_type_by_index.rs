use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByNameImagesByTypeByIndex {
    #[doc = "Item name"]
    pub name: String,
    #[doc = "Image Type"]
    pub r#type: String,
    #[doc = "Image Index"]
    pub index: i32,
    pub params: GetMusicgenresByNameImagesByTypeByIndexParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByNameImagesByTypeByIndexParams {
    #[doc = "The maximum image width to return."]
    #[serde(rename = "MaxWidth")]
    pub max_width: Option<i32>,
    #[doc = "The maximum image height to return."]
    #[serde(rename = "MaxHeight")]
    pub max_height: Option<i32>,
    #[doc = "The fixed image width to return."]
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[doc = "The fixed image height to return."]
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[doc = "Optional quality setting, from 0-100. Defaults to 90 and should suffice in most cases."]
    #[serde(rename = "Quality")]
    pub quality: Option<i32>,
    #[doc = "Optional. Supply the cache tag from the item object to receive strong caching headers."]
    #[serde(rename = "Tag")]
    pub tag: String,
    #[doc = "Specify if whitespace should be cropped out of the image. True/False. If unspecified, whitespace will be cropped from logos and clear art."]
    #[serde(rename = "CropWhitespace")]
    pub crop_whitespace: Option<bool>,
    #[doc = "Enable or disable image enhancers such as cover art."]
    #[serde(rename = "EnableImageEnhancers")]
    pub enable_image_enhancers: bool,
    #[doc = "Determines the output foramt of the image - original,gif,jpg,png"]
    #[serde(rename = "Format")]
    pub format: String,
    #[doc = "Optional. Add a played indicator"]
    #[serde(rename = "AddPlayedIndicator")]
    pub add_played_indicator: bool,
    #[doc = "Optional percent to render for the percent played overlay"]
    #[serde(rename = "PercentPlayed")]
    pub percent_played: Option<f64>,
    #[doc = "Optional unplayed count overlay to render"]
    #[serde(rename = "UnplayedCount")]
    pub unplayed_count: Option<i32>,
    #[doc = "Optional. Apply a background color for transparent images."]
    #[serde(rename = "BackgroundColor")]
    pub background_color: String,
    #[doc = "Optional. Apply a foreground layer on top of the image."]
    #[serde(rename = "ForegroundLayer")]
    pub foreground_layer: String,
}

impl Request for GetMusicgenresByNameImagesByTypeByIndex {
    type Response = ();

    type Body = ();

    type Params = GetMusicgenresByNameImagesByTypeByIndexParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/MusicGenres/{Name}/Images/{Type}/{Index}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Name}", &self.name.to_string_or_empty())
            .replace("{Type}", &self.r#type.to_string_or_empty())
            .replace("{Index}", &self.index.to_string_or_empty());

        Cow::Owned(path)
    }
}
