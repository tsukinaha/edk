use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDlnaProfileinfos {}

impl Request for GetDlnaProfileinfos {
    type Response = Vec<DlnaDeviceProfileInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Dlna/ProfileInfos";
}
