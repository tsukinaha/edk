use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostNotificationSmtpTestByUserid {
    #[doc = "User Id"]
    pub user_id: String,
}

impl Request for PostNotificationSmtpTestByUserid {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Notification/SMTP/Test/{UserID}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserID}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
