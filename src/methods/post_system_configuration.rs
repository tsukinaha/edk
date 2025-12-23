use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSystemConfiguration {
    pub body: ConfigurationServerConfiguration,
}

impl Request for PostSystemConfiguration {
    type Response = ();

    type Body = ConfigurationServerConfiguration;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/System/Configuration";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
