use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryVirtualfoldersPaths {
    pub body: LibraryAddMediaPath,
}

impl Request for PostLibraryVirtualfoldersPaths {
    type Response = ();

    type Body = LibraryAddMediaPath;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/VirtualFolders/Paths";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
