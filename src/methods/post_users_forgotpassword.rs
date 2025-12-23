use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersForgotpassword {
    pub body: ForgotPassword,
}

impl Request for PostUsersForgotpassword {
    type Response = UsersForgotPasswordResult;

    type Body = ForgotPassword;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/ForgotPassword";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
