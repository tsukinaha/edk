use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersForgotpasswordPin {
    pub body: ForgotPasswordPin,
}

impl Request for PostUsersForgotpasswordPin {
    type Response = UsersPinRedeemResult;

    type Body = ForgotPasswordPin;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/ForgotPassword/Pin";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
