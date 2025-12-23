use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdConfiguration {
    pub id: String,
    pub body: ConfigurationUserConfiguration,
}

impl Request for PostUsersByIdConfiguration {
    type Response = ();

    type Body = ConfigurationUserConfiguration;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{Id}/Configuration";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
