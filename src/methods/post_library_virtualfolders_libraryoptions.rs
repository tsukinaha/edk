use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryVirtualfoldersLibraryoptions {
    pub body: LibraryUpdateLibraryOptions,
}

impl Request for PostLibraryVirtualfoldersLibraryoptions {
    type Response = ();

    type Body = LibraryUpdateLibraryOptions;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/VirtualFolders/LibraryOptions";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
