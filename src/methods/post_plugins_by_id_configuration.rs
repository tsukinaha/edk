use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPluginsByIdConfiguration {
    #[doc = "Plugin Id"]
    pub id: String,
}

impl Request for PostPluginsByIdConfiguration {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Plugins/{Id}/Configuration";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
