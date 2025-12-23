use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteAuthKeysByKey {
    #[doc = "Auth Key"]
    pub key: String,
}

impl Request for DeleteAuthKeysByKey {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Auth/Keys/{Key}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Key}", &self.key.to_string_or_empty());

        Cow::Owned(path)
    }
}
