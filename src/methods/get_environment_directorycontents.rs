use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentDirectorycontents {
    pub params: GetEnvironmentDirectorycontentsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetEnvironmentDirectorycontentsParams {
    #[serde(rename = "Path")]
    pub path: String,
    #[doc = "An optional filter to include or exclude files from the results. true/false"]
    #[serde(rename = "IncludeFiles")]
    pub include_files: bool,
    #[doc = "An optional filter to include or exclude folders from the results. true/false"]
    #[serde(rename = "IncludeDirectories")]
    pub include_directories: bool,
}

impl Request for GetEnvironmentDirectorycontents {
    type Response = Vec<IoFileSystemEntryInfo>;

    type Body = ();

    type Params = GetEnvironmentDirectorycontentsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Environment/DirectoryContents";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
