use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteItemsByIdImagesByTypeByIndex {
    #[doc = "Item Id"]
    pub id: String,
    #[doc = "Image Type"]
    pub r#type: String,
    #[doc = "Image Index"]
    pub index: i32,
}

impl Request for DeleteItemsByIdImagesByTypeByIndex {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Items/{Id}/Images/{Type}/{Index}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Id}", &self.id.to_string_or_empty())
            .replace("{Type}", &self.r#type.to_string_or_empty())
            .replace("{Index}", &self.index.to_string_or_empty());

        Cow::Owned(path)
    }
}
