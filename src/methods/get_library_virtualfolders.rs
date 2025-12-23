use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLibraryVirtualfolders {}

impl Request for GetLibraryVirtualfolders {
    type Response = Vec<VirtualFolderInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Library/VirtualFolders";
}
