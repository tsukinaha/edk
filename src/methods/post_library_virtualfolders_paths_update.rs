use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryVirtualfoldersPathsUpdate {
    pub body: LibraryUpdateMediaPath,
}

impl Request for PostLibraryVirtualfoldersPathsUpdate {
    type Response = ();

    type Body = LibraryUpdateMediaPath;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/VirtualFolders/Paths/Update";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
