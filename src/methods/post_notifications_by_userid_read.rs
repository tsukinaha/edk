use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostNotificationsByUseridRead {
    #[doc = "User Id"]
    pub user_id: String,
    pub params: PostNotificationsByUseridReadParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostNotificationsByUseridReadParams {
    #[doc = "A list of notification ids, comma delimited"]
    #[serde(rename = "Ids")]
    pub ids: String,
}

impl Request for PostNotificationsByUseridRead {
    type Response = ();

    type Body = ();

    type Params = PostNotificationsByUseridReadParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Notifications/{UserId}/Read";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
