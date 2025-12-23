use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDlnaProfilesDefault {}

impl Request for GetDlnaProfilesDefault {
    type Response = DlnaDeviceProfile;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Dlna/Profiles/Default";
}
