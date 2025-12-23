use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDlnaProfilesById {
    pub id: String,
    pub body: DlnaDeviceProfile,
}

impl Request for PostDlnaProfilesById {
    type Response = ();

    type Body = DlnaDeviceProfile;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Dlna/Profiles/{Id}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
