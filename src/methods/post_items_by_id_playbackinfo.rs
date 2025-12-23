use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByIdPlaybackinfo {
    pub id: String,
    pub body: MediaInfoPlaybackInfoRequest,
}

impl Request for PostItemsByIdPlaybackinfo {
    type Response = MediaInfoPlaybackInfoResponse;

    type Body = MediaInfoPlaybackInfoRequest;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/{Id}/PlaybackInfo";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
