use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPackagesInstalledByName {
    #[doc = "Package name"]
    pub name: String,
    pub params: PostPackagesInstalledByNameParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostPackagesInstalledByNameParams {
    #[doc = "Guid of the associated assembly"]
    #[serde(rename = "AssemblyGuid")]
    pub assembly_guid: String,
    #[doc = "Optional version. Defaults to latest version."]
    #[serde(rename = "Version")]
    pub version: String,
    #[doc = "Optional update class (Dev, Beta, Release). Defaults to Release."]
    #[serde(rename = "UpdateClass")]
    pub update_class: String,
}

impl Request for PostPackagesInstalledByName {
    type Response = ();

    type Body = ();

    type Params = PostPackagesInstalledByNameParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Packages/Installed/{Name}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Name}", &self.name.to_string_or_empty());

        Cow::Owned(path)
    }
}
