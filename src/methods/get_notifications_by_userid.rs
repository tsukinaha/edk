use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetNotificationsByUserid {
    #[doc = "User Id"]
    pub user_id: String,
    pub params: GetNotificationsByUseridParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetNotificationsByUseridParams {
    #[doc = "An optional filter by IsRead"]
    #[serde(rename = "IsRead")]
    pub is_read: Option<bool>,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
}

impl Request for GetNotificationsByUserid {
    type Response = EmbyNotificationsApiNotificationResult;

    type Body = ();

    type Params = GetNotificationsByUseridParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Notifications/{UserId}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
