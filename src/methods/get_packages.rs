use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackages {
    pub params: GetPackagesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackagesParams {
    #[doc = "Optional package type filter (System/UserInstalled)"]
    #[serde(rename = "PackageType")]
    pub package_type: String,
    #[doc = "Optional. Filter by target system type. Allows multiple, comma delimited."]
    #[serde(rename = "TargetSystems")]
    pub target_systems: String,
    #[doc = "Optional. Filter by premium status"]
    #[serde(rename = "IsPremium")]
    pub is_premium: Option<bool>,
    #[doc = "Optional. Filter by package that contain adult content."]
    #[serde(rename = "IsAdult")]
    pub is_adult: Option<bool>,
}

impl Request for GetPackages {
    type Response = Vec<UpdatesPackageInfo>;

    type Body = ();

    type Params = GetPackagesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Packages";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
