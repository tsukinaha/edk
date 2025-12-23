use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdRemotesearchSubtitlesByLanguage {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "Language"]
    pub language: String,
    pub params: GetItemsByIdRemotesearchSubtitlesByLanguageParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdRemotesearchSubtitlesByLanguageParams {
    #[doc = "IsPerfectMatch"]
    #[serde(rename = "IsPerfectMatch")]
    pub is_perfect_match: Option<bool>,
    #[doc = "IsForced"]
    #[serde(rename = "IsForced")]
    pub is_forced: Option<bool>,
}

impl Request for GetItemsByIdRemotesearchSubtitlesByLanguage {
    type Response = Vec<RemoteSubtitleInfo>;

    type Body = ();

    type Params = GetItemsByIdRemotesearchSubtitlesByLanguageParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/RemoteSearch/Subtitles/{Language}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Language}", &self.language.to_string_or_empty());

        Cow::Owned(path)
    }
}
