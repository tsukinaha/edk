use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByNameInstantmix {
    #[doc = "The genre name"]
    pub name: String,
    pub params: GetMusicgenresByNameInstantmixParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByNameInstantmixParams {
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines, TrailerUrls"]
    #[serde(rename = "Fields")]
    pub fields: String,
}

impl Request for GetMusicgenresByNameInstantmix {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetMusicgenresByNameInstantmixParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/MusicGenres/{Name}/InstantMix";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
