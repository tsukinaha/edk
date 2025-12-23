use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsUserManageByActionById {
    #[doc = "action to perform"]
    pub action: String,
    #[doc = "user Id to perform the action on"]
    pub id: String,
}

impl Request for GetUserUsageStatsUserManageByActionById {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/user_manage/{Action}/{Id}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Action}", &self.action.to_string_or_empty())
            .replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
