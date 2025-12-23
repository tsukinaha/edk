use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryVirtualfolders {
    pub body: LibraryAddVirtualFolder,
}

impl Request for PostLibraryVirtualfolders {
    type Response = ();

    type Body = LibraryAddVirtualFolder;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/VirtualFolders";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
