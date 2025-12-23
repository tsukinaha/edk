use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvPrograms {
    pub body: LiveTvGetPrograms,
    pub params: PostLivetvProgramsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvProgramsParams {
    #[doc = "The channels to return guide information for."]
    #[serde(rename = "ChannelIds")]
    pub channel_ids: String,
    #[doc = "Optional filter by user id."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinStartDate")]
    pub min_start_date: String,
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
    #[doc = "The genres to return guide information for."]
    #[serde(rename = "GenreIds")]
    pub genre_ids: String,
}

impl Request for PostLivetvPrograms {
    type Response = QueryResultBaseItemDto;

    type Body = LiveTvGetPrograms;

    type Params = PostLivetvProgramsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/Programs";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
