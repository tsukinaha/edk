use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryVirtualfoldersName {
    pub body: LibraryRenameVirtualFolder,
}

impl Request for PostLibraryVirtualfoldersName {
    type Response = ();

    type Body = LibraryRenameVirtualFolder;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/VirtualFolders/Name";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
