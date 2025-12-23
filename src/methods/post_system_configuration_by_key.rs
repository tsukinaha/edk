use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSystemConfigurationByKey {
    #[doc = "Key"]
    pub key: String,
}

impl Request for PostSystemConfigurationByKey {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/System/Configuration/{Key}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Key}", &self.key.to_string_or_empty());

        Cow::Owned(path)
    }
}
