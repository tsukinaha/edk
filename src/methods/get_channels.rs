use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetChannels {
    pub params: GetChannelsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetChannelsParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
}

impl Request for GetChannels {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetChannelsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Channels";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
