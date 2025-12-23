use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentDefaultdirectorybrowser {}

impl Request for GetEnvironmentDefaultdirectorybrowser {
    type Response = DefaultDirectoryBrowserInfo;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Environment/DefaultDirectoryBrowser";
}
