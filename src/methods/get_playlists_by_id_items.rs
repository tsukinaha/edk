use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPlaylistsByIdItems {
    pub id: String,
    pub params: GetPlaylistsByIdItemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPlaylistsByIdItemsParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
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
}

impl Request for GetPlaylistsByIdItems {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetPlaylistsByIdItemsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Playlists/{Id}/Items";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
