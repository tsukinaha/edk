use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsByIdCommandByCommand {
    #[doc = "Session Id"]
    pub id: String,
    #[doc = "The command to send."]
    pub command: String,
}

impl Request for PostSessionsByIdCommandByCommand {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/{Id}/Command/{Command}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Command}", &self.command.to_string_or_empty());

        Cow::Owned(path)
    }
}
