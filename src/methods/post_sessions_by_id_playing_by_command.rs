use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdPlayingByCommand {
    #[doc = "Session Id"]
    pub id: String,
    pub command: String,
    pub body: PlaystateRequest,
}

impl Request for PostSessionsByIdPlayingByCommand {
    type Response = ();

    type Body = PlaystateRequest;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/{Id}/Playing/{Command}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Command}", &self.command.to_string_or_empty());

        Cow::Owned(path)
    }
}
