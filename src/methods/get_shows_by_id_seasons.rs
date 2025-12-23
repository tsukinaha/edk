use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetShowsByIdSeasons {
    #[doc = "The series id"]
    pub id: String,
    pub params: GetShowsByIdSeasonsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetShowsByIdSeasonsParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines, TrailerUrls"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional. Filter by special season."]
    #[serde(rename = "IsSpecialSeason")]
    pub is_special_season: Option<bool>,
    #[doc = "Optional filter by items that are missing episodes or not."]
    #[serde(rename = "IsMissing")]
    pub is_missing: Option<bool>,
    #[doc = "Optional. Return items that are siblings of a supplied item."]
    #[serde(rename = "AdjacentTo")]
    pub adjacent_to: String,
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
}

impl Request for GetShowsByIdSeasons {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetShowsByIdSeasonsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Shows/{Id}/Seasons";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
