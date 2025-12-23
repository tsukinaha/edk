use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSearchHints {
    pub params: GetSearchHintsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSearchHintsParams {
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. Supply a user id to search within a user's library or omit to search all."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "The search term to filter on"]
    #[serde(rename = "SearchTerm")]
    pub search_term: String,
    #[serde(rename = "IncludePeople")]
    pub include_people: bool,
    #[serde(rename = "IncludeMedia")]
    pub include_media: bool,
    #[serde(rename = "IncludeGenres")]
    pub include_genres: bool,
    #[serde(rename = "IncludeStudios")]
    pub include_studios: bool,
    #[serde(rename = "IncludeArtists")]
    pub include_artists: bool,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "ExcludeItemTypes")]
    pub exclude_item_types: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "MediaTypes")]
    pub media_types: String,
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
}

impl Request for GetSearchHints {
    type Response = SearchSearchHintResult;

    type Body = ();

    type Params = GetSearchHintsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Search/Hints";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
