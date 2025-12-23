use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPersonsByName {
    #[doc = "The person name"]
    pub name: String,
    pub params: GetPersonsByNameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPersonsByNameParams {
    #[doc = "Optional. Filter by user id, and attach user data"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetPersonsByName {
    type Response = BaseItemDto;

    type Body = ();

    type Params = GetPersonsByNameParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Persons/{Name}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
