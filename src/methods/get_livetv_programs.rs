use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvPrograms {
    pub params: GetLivetvProgramsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvProgramsParams {
    #[doc = "The channels to return guide information for."]
    #[serde(rename = "ChannelIds")]
    pub channel_ids: String,
    #[doc = "Optional filter by user id."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinStartDate")]
    pub min_start_date: String,
    #[doc = "Optional. Filter by programs that have completed airing, or not."]
    #[serde(rename = "HasAired")]
    pub has_aired: Option<bool>,
    #[doc = "Optional. The maximum premiere date. Format = ISO"]
    #[serde(rename = "MaxStartDate")]
    pub max_start_date: String,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinEndDate")]
    pub min_end_date: String,
    #[doc = "Optional. The maximum premiere date. Format = ISO"]
    #[serde(rename = "MaxEndDate")]
    pub max_end_date: String,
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
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. Specify one or more sort orders, comma delimeted. Options: Name, StartDate"]
    #[serde(rename = "SortBy")]
    pub sort_by: String,
    #[doc = "Sort Order - Ascending,Descending"]
    #[serde(rename = "SortOrder")]
    pub sort_order: String,
    #[doc = "The genres to return guide information for."]
    #[serde(rename = "GenreIds")]
    pub genre_ids: String,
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
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
}

impl Request for GetLivetvPrograms {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLivetvProgramsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Programs";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
