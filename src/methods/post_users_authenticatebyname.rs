use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Authenticate a user by nane and password. A 200 status code indicates success, while anything in the 400 or 500 range indicates failure --- No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersAuthenticatebyname {
    pub body: AuthenticateUserByName,
}

impl Request for PostUsersAuthenticatebyname {
    type Response = AuthenticationAuthenticationResult;

    type Body = AuthenticateUserByName;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/AuthenticateByName";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
