use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetNewsProduct {
    pub params: GetNewsProductParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetNewsProductParams {
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
}

impl Request for GetNewsProduct {
    type Response = QueryResultNewsNewsItem;

    type Body = ();

    type Params = GetNewsProductParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/News/Product";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
