use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetChannelsItemsLatest {}

impl Request for GetChannelsItemsLatest {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Channels/Items/Latest";
}
