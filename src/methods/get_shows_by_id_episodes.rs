use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetShowsByIdEpisodes {
    #[doc = "The series id"]
    pub id: String,
    pub params: GetShowsByIdEpisodesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetShowsByIdEpisodesParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines, TrailerUrls"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional filter by season number."]
    #[serde(rename = "Season")]
    pub season: Option<i32>,
    #[doc = "Optional. Filter by season id"]
    #[serde(rename = "SeasonId")]
    pub season_id: String,
    #[doc = "Optional filter by items that are missing episodes or not."]
    #[serde(rename = "IsMissing")]
    pub is_missing: Option<bool>,
    #[doc = "Optional. Return items that are siblings of a supplied item."]
    #[serde(rename = "AdjacentTo")]
    pub adjacent_to: String,
    #[doc = "Optional. Skip through the list until a given item is found."]
    #[serde(rename = "StartItemId")]
    pub start_item_id: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
    #[doc = "Optional. Specify one or more sort orders, comma delimeted. Options: Album, AlbumArtist, Artist, Budget, CommunityRating, CriticRating, DateCreated, DatePlayed, PlayCount, PremiereDate, ProductionYear, SortName, Random, Revenue, Runtime"]
    #[serde(rename = "SortBy")]
    pub sort_by: String,
    #[doc = "Sort Order - Ascending,Descending"]
    #[serde(rename = "SortOrder")]
    pub sort_order: String,
}

impl Request for GetShowsByIdEpisodes {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetShowsByIdEpisodesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Shows/{Id}/Episodes";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
