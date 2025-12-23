use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetAuthKeys {}

impl Request for GetAuthKeys {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Auth/Keys";
}
