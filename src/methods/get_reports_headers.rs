use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetReportsHeaders {
    pub params: GetReportsHeadersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetReportsHeadersParams {
    #[doc = "The report view. Values (ReportData, ReportActivities)"]
    #[serde(rename = "ReportView")]
    pub report_view: String,
    #[doc = "The report display type. Values (None, Screen, Export, ScreenExport)"]
    #[serde(rename = "DisplayType")]
    pub display_type: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Optional. The columns to show."]
    #[serde(rename = "ReportColumns")]
    pub report_columns: String,
}

impl Request for GetReportsHeaders {
    type Response = Vec<EmbyReportsApiModelReportHeader>;

    type Body = ();

    type Params = GetReportsHeadersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Reports/Headers";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
