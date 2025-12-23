use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelsById {
    #[doc = "Channel Id"]
    pub id: String,
    pub params: GetLivetvChannelsByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvChannelsByIdParams {
    #[doc = "Optional attach user data."]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for GetLivetvChannelsById {
    type Response = BaseItemDto;

    type Body = ();

    type Params = GetLivetvChannelsByIdParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Channels/{Id}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
