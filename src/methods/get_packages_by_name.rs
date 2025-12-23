use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackagesByName {
    #[doc = "The name of the package"]
    pub name: String,
    pub params: GetPackagesByNameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetPackagesByNameParams {
    #[doc = "The guid of the associated assembly"]
    #[serde(rename = "AssemblyGuid")]
    pub assembly_guid: String,
}

impl Request for GetPackagesByName {
    type Response = UpdatesPackageInfo;

    type Body = ();

    type Params = GetPackagesByNameParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Packages/{Name}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
