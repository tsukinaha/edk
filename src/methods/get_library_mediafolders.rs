use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLibraryMediafolders {
    pub params: GetLibraryMediafoldersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLibraryMediafoldersParams {
    #[doc = "Optional. Filter by folders that are marked hidden, or not."]
    #[serde(rename = "IsHidden")]
    pub is_hidden: Option<bool>,
}

impl Request for GetLibraryMediafolders {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLibraryMediafoldersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Library/MediaFolders";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
