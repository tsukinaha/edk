use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvProgramsRecommended {
    pub params: GetLivetvProgramsRecommendedParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvProgramsRecommendedParams {
    #[doc = "Optional filter by user id."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. Filter by programs that are currently airing, or not."]
    #[serde(rename = "IsAiring")]
    pub is_airing: Option<bool>,
    #[doc = "Optional. Filter by programs that have completed airing, or not."]
    #[serde(rename = "HasAired")]
    pub has_aired: Option<bool>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsSeries")]
    pub is_series: Option<bool>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsMovie")]
    pub is_movie: Option<bool>,
    #[doc = "Optional filter for news."]
    #[serde(rename = "IsNews")]
    pub is_news: Option<bool>,
    #[doc = "Optional filter for kids."]
    #[serde(rename = "IsKids")]
    pub is_kids: Option<bool>,
    #[doc = "Optional filter for sports."]
    #[serde(rename = "IsSports")]
    pub is_sports: Option<bool>,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "The genres to return guide information for."]
    #[serde(rename = "GenreIds")]
    pub genre_ids: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
}

impl Request for GetLivetvProgramsRecommended {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLivetvProgramsRecommendedParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Programs/Recommended";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
