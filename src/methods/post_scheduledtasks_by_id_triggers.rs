use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostScheduledtasksByIdTriggers {
    pub id: String,
    pub body: Vec<TasksTaskTriggerInfo>,
}

impl Request for PostScheduledtasksByIdTriggers {
    type Response = ();

    type Body = Vec<TasksTaskTriggerInfo>;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/ScheduledTasks/{Id}/Triggers";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
