use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridItemsByIdRating {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: PostUsersByUseridItemsByIdRatingParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByUseridItemsByIdRatingParams {
    #[doc = "Whether the user likes the item or not. true/false"]
    #[serde(rename = "Likes")]
    pub likes: bool,
}

impl Request for PostUsersByUseridItemsByIdRating {
    type Response = UserItemDataDto;

    type Body = ();

    type Params = PostUsersByUseridItemsByIdRatingParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{UserId}/Items/{Id}/Rating";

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
