use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEncodingCodecconfigurationDefaults {}

impl Request for GetEncodingCodecconfigurationDefaults {
    type Response = Vec<ConfigurationCodecConfiguration>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Encoding/CodecConfiguration/Defaults";
}
