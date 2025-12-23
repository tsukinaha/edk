use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridSuggestions {
    pub user_id: String,
}

impl Request for GetUsersByUseridSuggestions {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Users/{UserId}/Suggestions";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
