use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSystemRestart {}

impl Request for PostSystemRestart {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/System/Restart";
}
