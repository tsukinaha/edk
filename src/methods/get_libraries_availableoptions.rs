use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLibrariesAvailableoptions {}

impl Request for GetLibrariesAvailableoptions {
    type Response = LibraryLibraryOptionsResult;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Libraries/AvailableOptions";
}
