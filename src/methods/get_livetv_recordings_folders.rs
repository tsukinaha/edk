use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsFolders {
    pub params: GetLivetvRecordingsFoldersParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsFoldersParams {
    #[doc = "Optional filter by user and attach user data."]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetLivetvRecordingsFolders {
    type Response = Vec<BaseItemDto>;

    type Body = ();

    type Params = GetLivetvRecordingsFoldersParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Recordings/Folders";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
