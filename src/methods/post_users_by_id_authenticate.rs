use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersByIdAuthenticate {
    pub id: String,
    pub body: AuthenticateUser,
}

impl Request for PostUsersByIdAuthenticate {
    type Response = AuthenticationAuthenticationResult;

    type Body = AuthenticateUser;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/{Id}/Authenticate";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
