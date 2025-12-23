use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsers {
    pub params: GetUsersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersParams {
    #[doc = "Optional filter by IsHidden=true or false"]
    #[serde(rename = "IsHidden")]
    pub is_hidden: Option<bool>,
    #[doc = "Optional filter by IsDisabled=true or false"]
    #[serde(rename = "IsDisabled")]
    pub is_disabled: Option<bool>,
}

impl Request for GetUsers {
    type Response = Vec<UserDto>;

    type Body = ();

    type Params = GetUsersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Users";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
