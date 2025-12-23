use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsLoadBackup {
    pub params: GetUserUsageStatsLoadBackupParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUserUsageStatsLoadBackupParams {
    #[doc = "File name of file to load"]
    #[serde(rename = "backupfile")]
    pub backupfile: String,
}

impl Request for GetUserUsageStatsLoadBackup {
    type Response = ();

    type Body = ();

    type Params = GetUserUsageStatsLoadBackupParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/user_usage_stats/load_backup";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
