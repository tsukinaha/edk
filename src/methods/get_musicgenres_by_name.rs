use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByName {
    #[doc = "The genre name"]
    pub name: String,
    pub params: GetMusicgenresByNameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetMusicgenresByNameParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetMusicgenresByName {
    type Response = BaseItemDto;

    type Body = ();

    type Params = GetMusicgenresByNameParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/MusicGenres/{Name}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
