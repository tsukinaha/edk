use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMoviesRecommendations {
    pub params: GetMoviesRecommendationsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMoviesRecommendationsParams {
    #[doc = "The max number of categories to return"]
    #[serde(rename = "CategoryLimit")]
    pub category_limit: i32,
    #[doc = "The max number of items to return per category"]
    #[serde(rename = "ItemLimit")]
    pub item_limit: i32,
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Specify this to localize the search to a specific item or folder. Omit to use the root"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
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

impl Request for GetMoviesRecommendations {
    type Response = Vec<RecommendationDto>;

    type Body = ();

    type Params = GetMoviesRecommendationsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Movies/Recommendations";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
