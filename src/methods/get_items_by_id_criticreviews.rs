use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdCriticreviews {
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetItemsByIdCriticreviewsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdCriticreviewsParams {
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
}

impl Request for GetItemsByIdCriticreviews {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetItemsByIdCriticreviewsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/CriticReviews";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
