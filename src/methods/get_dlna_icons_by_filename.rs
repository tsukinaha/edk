use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDlnaIconsByFilename {
    #[doc = "The icon filename"]
    pub filename: String,
    pub params: GetDlnaIconsByFilenameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDlnaIconsByFilenameParams {
    #[doc = "Server UuId"]
    #[serde(rename = "UuId")]
    pub uu_id: String,
}

impl Request for GetDlnaIconsByFilename {
    type Response = ();

    type Body = ();

    type Params = GetDlnaIconsByFilenameParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Dlna/icons/{Filename}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Filename}", &self.filename.to_string_or_empty());

        Cow::Owned(path)
    }
}
