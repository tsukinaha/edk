use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteItems {
    pub params: DeleteItemsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DeleteItemsParams {
    #[doc = "Ids"]
    #[serde(rename = "Ids")]
    pub ids: String,
}

impl Request for DeleteItems {
    type Response = ();

    type Body = ();

    type Params = DeleteItemsParams;

    const METHOD: Method = Method::DELETE;

    const PATH: &'static str = "/Items";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
