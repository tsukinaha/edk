use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayeditemsById {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostUsersByUseridPlayeditemsByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridPlayeditemsByIdParams {
    #[doc = "The date the item was played (if any). Format = yyyyMMddHHmmss"]
    #[serde(rename = "DatePlayed")]
    pub date_played: String,
}

impl Request for PostUsersByUseridPlayeditemsById {
    type Response = UserItemDataDto;

    type Body = ();

    type Params = PostUsersByUseridPlayeditemsByIdParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{UserId}/PlayedItems/{Id}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{UserId}", &self.user_id.to_string_or_empty())
            .replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
