use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSystemActivitylogEntries {
    pub params: GetSystemActivitylogEntriesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSystemActivitylogEntriesParams {
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. The minimum date. Format = ISO"]
    #[serde(rename = "MinDate")]
    pub min_date: String,
}

impl Request for GetSystemActivitylogEntries {
    type Response = QueryResultActivityLogEntry;

    type Body = ();

    type Params = GetSystemActivitylogEntriesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/System/ActivityLog/Entries";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
