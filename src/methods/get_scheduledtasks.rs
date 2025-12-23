use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetScheduledtasks {
    pub params: GetScheduledtasksParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetScheduledtasksParams {
    #[doc = "Optional filter tasks that are hidden, or not."]
    #[serde(rename = "IsHidden")]
    pub is_hidden: Option<bool>,
    #[doc = "Optional filter tasks that are enabled, or not."]
    #[serde(rename = "IsEnabled")]
    pub is_enabled: Option<bool>,
}

impl Request for GetScheduledtasks {
    type Response = Vec<TasksTaskInfo>;

    type Body = ();

    type Params = GetScheduledtasksParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/ScheduledTasks";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
