use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvTunersDiscvover {}

impl Request for GetLivetvTunersDiscvover {
    type Response = Vec<LiveTvTunerHostInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Tuners/Discvover";
}
