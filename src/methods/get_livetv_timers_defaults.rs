use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvTimersDefaults {
    pub params: GetLivetvTimersDefaultsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvTimersDefaultsParams {
    #[doc = "Optional, to attach default values based on a program."]
    #[serde(rename = "ProgramId")]
    pub program_id: String,
}

impl Request for GetLivetvTimersDefaults {
    type Response = LiveTvSeriesTimerInfoDto;

    type Body = ();

    type Params = GetLivetvTimersDefaultsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Timers/Defaults";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
