use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetSystemWakeonlaninfo {}

impl Request for GetSystemWakeonlaninfo {
    type Response = Vec<WakeOnLanInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/System/WakeOnLanInfo";
}
