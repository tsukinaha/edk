use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdConnectLink {
    #[doc = "User Id"]
    pub id: String,
    pub params: PostUsersByIdConnectLinkParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdConnectLinkParams {
    #[doc = "Connect username"]
    #[serde(rename = "ConnectUsername")]
    pub connect_username: String,
}

impl Request for PostUsersByIdConnectLink {
    type Response = ConnectUserLinkResult;

    type Body = ();

    type Params = PostUsersByIdConnectLinkParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{Id}/Connect/Link";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
