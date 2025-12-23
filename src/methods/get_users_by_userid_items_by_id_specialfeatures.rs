use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridItemsByIdSpecialfeatures {
    #[doc = "User Id"]
    pub user_id: String,
    #[doc = "Movie Id"]
    pub id: String,
}

impl Request for GetUsersByUseridItemsByIdSpecialfeatures {
    type Response = Vec<BaseItemDto>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Users/{UserId}/Items/{Id}/SpecialFeatures";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{UserId}", &self.user_id.to_string_or_empty())
            .replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
