use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLibrarySelectablemediafolders {}

impl Request for GetLibrarySelectablemediafolders {
    type Response = Vec<LibraryMediaFolder>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Library/SelectableMediaFolders";
}
