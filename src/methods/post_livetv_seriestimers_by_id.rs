use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLivetvSeriestimersById {
    pub id: String,
    pub body: LiveTvSeriesTimerInfoDto,
}

impl Request for PostLivetvSeriestimersById {
    type Response = ();

    type Body = LiveTvSeriesTimerInfoDto;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/LiveTv/SeriesTimers/{Id}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
