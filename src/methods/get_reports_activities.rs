use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetReportsActivities {
    pub params: GetReportsActivitiesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetReportsActivitiesParams {
    #[doc = "The report view. Values (ReportData, ReportActivities)"]
    #[serde(rename = "ReportView")]
    pub report_view: String,
    #[doc = "The report display type. Values (None, Screen, Export, ScreenExport)"]
    #[serde(rename = "DisplayType")]
    pub display_type: String,
    #[doc = "Optional. If specified, results will include all records."]
    #[serde(rename = "HasQueryLimit")]
    pub has_query_limit: bool,
    #[doc = "Optional. If specified, results will include grouped records."]
    #[serde(rename = "GroupBy")]
    pub group_by: String,
    #[doc = "Optional. The columns to show."]
    #[serde(rename = "ReportColumns")]
    pub report_columns: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
}

impl Request for GetReportsActivities {
    type Response = EmbyReportsApiModelReportResult;

    type Body = ();

    type Params = GetReportsActivitiesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Reports/Activities";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
