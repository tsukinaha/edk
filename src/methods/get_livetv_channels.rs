use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannels {
    pub params: GetLivetvChannelsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelsParams {
    #[doc = "Optional filter by channel type."]
    #[serde(rename = "Type")]
    pub r#type: String,
    #[doc = "Optional filter by user and attach user data."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsMovie")]
    pub is_movie: Option<bool>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsSeries")]
    pub is_series: Option<bool>,
    #[doc = "Optional filter for news."]
    #[serde(rename = "IsNews")]
    pub is_news: Option<bool>,
    #[doc = "Optional filter for kids."]
    #[serde(rename = "IsKids")]
    pub is_kids: Option<bool>,
    #[doc = "Optional filter for sports."]
    #[serde(rename = "IsSports")]
    pub is_sports: Option<bool>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Filter by channels that are favorites, or not."]
    #[serde(rename = "IsFavorite")]
    pub is_favorite: Option<bool>,
    #[doc = "Filter by channels that are liked, or not."]
    #[serde(rename = "IsLiked")]
    pub is_liked: Option<bool>,
    #[doc = "Filter by channels that are disliked, or not."]
    #[serde(rename = "IsDisliked")]
    pub is_disliked: Option<bool>,
    #[doc = "Incorporate favorite and like status into channel sorting."]
    #[serde(rename = "EnableFavoriteSorting")]
    pub enable_favorite_sorting: bool,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional. Adds current program info to each channel"]
    #[serde(rename = "AddCurrentProgram")]
    pub add_current_program: bool,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
}

impl Request for GetLivetvChannels {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLivetvChannelsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Channels";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
