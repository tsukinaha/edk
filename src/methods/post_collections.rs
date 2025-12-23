use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostCollections {
    pub params: PostCollectionsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostCollectionsParams {
    #[doc = "Whether or not to lock the new collection."]
    #[serde(rename = "IsLocked")]
    pub is_locked: bool,
    #[doc = "The name of the new collection."]
    #[serde(rename = "Name")]
    pub name: String,
    #[doc = "Optional - create the collection within a specific folder"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
    #[doc = "Item Ids to add to the collection"]
    #[serde(rename = "Ids")]
    pub ids: String,
}

impl Request for PostCollections {
    type Response = CollectionsCollectionCreationResult;

    type Body = ();

    type Params = PostCollectionsParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Collections";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
