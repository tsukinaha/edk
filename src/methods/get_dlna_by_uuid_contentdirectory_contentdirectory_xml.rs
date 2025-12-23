use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDlnaByUuidContentdirectoryContentdirectoryXml {
    #[doc = "Server UuId"]
    pub uu_id: String,
}

impl Request for GetDlnaByUuidContentdirectoryContentdirectoryXml {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Dlna/{UuId}/contentdirectory/contentdirectory.xml";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UuId}", &self.uu_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
