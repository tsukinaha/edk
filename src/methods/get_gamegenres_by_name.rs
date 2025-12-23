use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetGamegenresByName {
    #[doc = "The genre name"]
    pub name: String,
    pub params: GetGamegenresByNameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetGamegenresByNameParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetGamegenresByName {
    type Response = BaseItemDto;

    type Body = ();

    type Params = GetGamegenresByNameParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/GameGenres/{Name}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
