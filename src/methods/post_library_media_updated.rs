use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostLibraryMediaUpdated {
    pub body: LibraryPostUpdatedMedia,
}

impl Request for PostLibraryMediaUpdated {
    type Response = ();

    type Body = LibraryPostUpdatedMedia;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Library/Media/Updated";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
