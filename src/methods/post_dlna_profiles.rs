use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDlnaProfiles {
    pub body: DlnaDeviceProfile,
}

impl Request for PostDlnaProfiles {
    type Response = ();

    type Body = DlnaDeviceProfile;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Dlna/Profiles";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
