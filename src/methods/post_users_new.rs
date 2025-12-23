use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostUsersNew {
    pub body: CreateUserByName,
}

impl Request for PostUsersNew {
    type Response = UserDto;

    type Body = CreateUserByName;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Users/New";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
