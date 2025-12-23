use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsByBreakdowntypeBreakdownreport {
    #[doc = "Breakdown type"]
    pub breakdown_type: String,
    pub params: GetUserUsageStatsByBreakdowntypeBreakdownreportParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsByBreakdowntypeBreakdownreportParams {
    #[doc = "Number of Days"]
    #[serde(rename = "days")]
    pub days: i32,
    #[doc = "End date of the report in yyyy-MM-dd format"]
    #[serde(rename = "end_date")]
    pub end_date: String,
}

impl Request for GetUserUsageStatsByBreakdowntypeBreakdownreport {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsByBreakdowntypeBreakdownreportParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/{BreakdownType}/BreakdownReport";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{BreakdownType}", &self.breakdown_type.to_string_or_empty());

        Cow::Owned(path)
    }
}
