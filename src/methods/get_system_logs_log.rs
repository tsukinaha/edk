use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSystemLogsLog {
    pub params: GetSystemLogsLogParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSystemLogsLogParams {
    #[doc = "The log file name."]
    #[serde(rename = "Name")]
    pub name: String,
}

impl Request for GetSystemLogsLog {
    type Response = ();

    type Body = ();

    type Params = GetSystemLogsLogParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/System/Logs/Log";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
