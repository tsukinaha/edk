use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdMessage {
    #[doc = "Session Id"]
    pub id: String,
    pub params: PostSessionsByIdMessageParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdMessageParams {
    #[doc = "The message text."]
    #[serde(rename = "Text")]
    pub text: String,
    #[doc = "The message header."]
    #[serde(rename = "Header")]
    pub header: String,
    #[doc = "The message timeout. If omitted the user will have to confirm viewing the message."]
    #[serde(rename = "TimeoutMs")]
    pub timeout_ms: Option<i64>,
}

impl Request for PostSessionsByIdMessage {
    type Response = ();

    type Body = ();

    type Params = PostSessionsByIdMessageParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/{Id}/Message";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
