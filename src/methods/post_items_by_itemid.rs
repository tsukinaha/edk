use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsByItemid {
    #[doc = "The id of the item"]
    pub item_id: String,
    pub body: BaseItemDto,
}

impl Request for PostItemsByItemid {
    type Response = ();

    type Body = BaseItemDto;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/{ItemId}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{ItemId}", &self.item_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
