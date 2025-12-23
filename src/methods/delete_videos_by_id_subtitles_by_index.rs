use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteVideosByIdSubtitlesByIndex {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "The subtitle stream index"]
    pub index: i32,
}

impl Request for DeleteVideosByIdSubtitlesByIndex {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Videos/{Id}/Subtitles/{Index}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Index}", &self.index.to_string_or_empty());

        Cow::Owned(path)
    }
}
