use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEncodingCodecinformationVideo {}

impl Request for GetEncodingCodecinformationVideo {
    type Response = Vec<MediaEncodingCodecsVideoCodecsVideoCodecBase>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Encoding/CodecInformation/Video";
}
