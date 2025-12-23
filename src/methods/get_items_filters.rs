use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsFilters {
    pub params: GetItemsFiltersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsFiltersParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Specify this to localize the search to a specific item or folder. Omit to use the root"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Optional filter by MediaType. Allows multiple, comma delimited."]
    #[serde(rename = "MediaTypes")]
    pub media_types: String,
}

impl Request for GetItemsFilters {
    type Response = QueryFiltersLegacy;

    type Body = ();

    type Params = GetItemsFiltersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/Filters";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
