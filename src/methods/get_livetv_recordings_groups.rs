use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsGroups {
    pub params: GetLivetvRecordingsGroupsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsGroupsParams {
    #[doc = "Optional filter by user and attach user data."]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetLivetvRecordingsGroups {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLivetvRecordingsGroupsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Recordings/Groups";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
