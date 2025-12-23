use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteSessionsByIdUsersByUserid {
    #[doc = "Session Id"]
    pub id: String,
    #[doc = "UserId Id"]
    pub user_id: String,
}

impl Request for DeleteSessionsByIdUsersByUserid {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Sessions/{Id}/Users/{UserId}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
