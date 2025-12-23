use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentNetworkdevices {}

impl Request for GetEnvironmentNetworkdevices {
    type Response = Vec<IoFileSystemEntryInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Environment/NetworkDevices";
}
