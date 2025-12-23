use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsCounts {
    pub params: GetItemsCountsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsCountsParams {
    #[doc = "Optional. Get counts from a specific user's library."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. Get counts of favorite items"]
    #[serde(rename = "IsFavorite")]
    pub is_favorite: Option<bool>,
}

impl Request for GetItemsCounts {
    type Response = ItemCounts;

    type Body = ();

    type Params = GetItemsCountsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/Counts";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
