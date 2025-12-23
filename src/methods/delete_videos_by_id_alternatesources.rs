use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteVideosByIdAlternatesources {
    #[doc = "Item Id"]
    pub id: String,
}

impl Request for DeleteVideosByIdAlternatesources {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Videos/{Id}/AlternateSources";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
