use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadItemsByIdImagesByTypeByIndexByTagByFormatByMaxwidthByMaxheightByPercentplayedByUnplayedcount { # [doc = "Item Id"] pub id : String , # [doc = "The maximum image width to return."] pub max_width : Option < i32 > , # [doc = "The maximum image height to return."] pub max_height : Option < i32 > , # [doc = "Optional. Supply the cache tag from the item object to receive strong caching headers."] pub tag : String , # [doc = "Determines the output foramt of the image - original,gif,jpg,png"] pub format : String , # [doc = "Optional percent to render for the percent played overlay"] pub percent_played : Option < f64 > , # [doc = "Optional unplayed count overlay to render"] pub unplayed_count : Option < i32 > , # [doc = "Image Type"] pub r#type : String , # [doc = "Image Index"] pub index : i32 , pub params : HeadItemsByIdImagesByTypeByIndexByTagByFormatByMaxwidthByMaxheightByPercentplayedByUnplayedcountParams , }

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct HeadItemsByIdImagesByTypeByIndexByTagByFormatByMaxwidthByMaxheightByPercentplayedByUnplayedcountParams
{
    #[doc = "The fixed image width to return."]
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[doc = "The fixed image height to return."]
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[doc = "Optional quality setting, from 0-100. Defaults to 90 and should suffice in most cases."]
    #[serde(rename = "Quality")]
    pub quality: Option<i32>,
    #[doc = "Specify if whitespace should be cropped out of the image. True/False. If unspecified, whitespace will be cropped from logos and clear art."]
    #[serde(rename = "CropWhitespace")]
    pub crop_whitespace: Option<bool>,
    #[doc = "Enable or disable image enhancers such as cover art."]
    #[serde(rename = "EnableImageEnhancers")]
    pub enable_image_enhancers: bool,
    #[doc = "Optional. Add a played indicator"]
    #[serde(rename = "AddPlayedIndicator")]
    pub add_played_indicator: bool,
    #[doc = "Optional. Apply a background color for transparent images."]
    #[serde(rename = "BackgroundColor")]
    pub background_color: String,
    #[doc = "Optional. Apply a foreground layer on top of the image."]
    #[serde(rename = "ForegroundLayer")]
    pub foreground_layer: String,
}

impl Request for HeadItemsByIdImagesByTypeByIndexByTagByFormatByMaxwidthByMaxheightByPercentplayedByUnplayedcount { type Response = () ; type Body = () ; type Params = HeadItemsByIdImagesByTypeByIndexByTagByFormatByMaxwidthByMaxheightByPercentplayedByUnplayedcountParams ; const METHOD : Method = Method :: HEAD ; const PATH : & 'static str = "/Items/{Id}/Images/{Type}/{Index}/{Tag}/{Format}/{MaxWidth}/{MaxHeight}/{PercentPlayed}/{UnplayedCount}" ; fn params (& self) -> Option < & Self :: Params > { Some (& self . params) } fn path (& self) -> Cow < 'static , str > { let path = Self :: PATH . replace ("{Id}" , & self . id . to_string_or_empty ()) . replace ("{MaxWidth}" , & self . max_width . to_string_or_empty ()) . replace ("{MaxHeight}" , & self . max_height . to_string_or_empty ()) . replace ("{Tag}" , & self . tag . to_string_or_empty ()) . replace ("{Format}" , & self . format . to_string_or_empty ()) . replace ("{PercentPlayed}" , & self . percent_played . to_string_or_empty ()) . replace ("{UnplayedCount}" , & self . unplayed_count . to_string_or_empty ()) . replace ("{Type}" , & self . r#type . to_string_or_empty ()) . replace ("{Index}" , & self . index . to_string_or_empty ()) ; Cow :: Owned (path) } }
