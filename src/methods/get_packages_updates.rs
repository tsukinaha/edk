use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackagesUpdates {
    pub params: GetPackagesUpdatesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackagesUpdatesParams {
    #[doc = "Package type filter (System/UserInstalled)"]
    #[serde(rename = "PackageType")]
    pub package_type: String,
}

impl Request for GetPackagesUpdates {
    type Response = Vec<UpdatesPackageVersionInfo>;

    type Body = ();

    type Params = GetPackagesUpdatesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Packages/Updates";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
