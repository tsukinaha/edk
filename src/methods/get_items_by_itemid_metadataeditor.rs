use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByItemidMetadataeditor {
    #[doc = "The id of the item"]
    pub item_id: String,
}

impl Request for GetItemsByItemidMetadataeditor {
    type Response = MetadataEditorInfo;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{ItemId}/MetadataEditor";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{ItemId}", &self.item_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
