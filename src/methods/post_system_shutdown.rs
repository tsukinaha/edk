use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSystemShutdown {}

impl Request for PostSystemShutdown {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/System/Shutdown";
}
