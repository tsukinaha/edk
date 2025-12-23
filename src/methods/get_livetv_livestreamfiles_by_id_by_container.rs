use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvLivestreamfilesByIdByContainer {
    pub id: String,
    pub container: String,
}

impl Request for GetLivetvLivestreamfilesByIdByContainer {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/LiveStreamFiles/{Id}/stream.{Container}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Container}", &self.container.to_string_or_empty());

        Cow::Owned(path)
    }
}
