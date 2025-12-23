use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetGamesSystemsummaries {
    pub params: GetGamesSystemsummariesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetGamesSystemsummariesParams {
    #[doc = "Optional. Filter by user id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetGamesSystemsummaries {
    type Response = Vec<GameSystemSummary>;

    type Body = ();

    type Params = GetGamesSystemsummariesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Games/SystemSummaries";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
