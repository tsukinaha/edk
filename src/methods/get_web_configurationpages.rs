use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetWebConfigurationpages {}

impl Request for GetWebConfigurationpages {
    type Response = Vec<WebDashboardApiConfigurationPageInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/web/ConfigurationPages";
}
