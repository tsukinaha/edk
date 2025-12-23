use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDisplaypreferencesById {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetDisplaypreferencesByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetDisplaypreferencesByIdParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Client"]
    #[serde(rename = "Client")]
    pub client: String,
}

impl Request for GetDisplaypreferencesById {
    type Response = DisplayPreferences;

    type Body = ();

    type Params = GetDisplaypreferencesByIdParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/DisplayPreferences/{Id}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
