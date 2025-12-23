use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsByUseridByDateGetitems {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "UTC DateTime, Format yyyy-MM-dd"]
    pub date: String,
    pub params: GetUserUsageStatsByUseridByDateGetitemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsByUseridByDateGetitemsParams {
    #[doc = "Comma separated list of media types to filter (movies,series)"]
    #[serde(rename = "Filter")]
    pub filter: String,
}

impl Request for GetUserUsageStatsByUseridByDateGetitems {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsByUseridByDateGetitemsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/{UserID}/{Date}/GetItems";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{UserID}", &self.user_id.to_string_or_empty())
            .replace("{Date}", &self.date.to_string_or_empty());

        Cow::Owned(path)
    }
}
