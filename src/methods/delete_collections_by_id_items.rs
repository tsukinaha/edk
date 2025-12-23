use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteCollectionsByIdItems {
    pub id: String,
    pub params: DeleteCollectionsByIdItemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteCollectionsByIdItemsParams {
    #[doc = "Item id, comma delimited"]
    #[serde(rename = "Ids")]
    pub ids: String,
}

impl Request for DeleteCollectionsByIdItems {
    type Response = ();

    type Body = ();

    type Params = DeleteCollectionsByIdItemsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Collections/{Id}/Items";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
