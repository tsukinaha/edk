use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetImagesGeneralByNameByType {
    #[doc = "The name of the image"]
    pub name: String,
    #[doc = "Image Type (primary, backdrop, logo, etc)."]
    pub r#type: String,
}

impl Request for GetImagesGeneralByNameByType {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Images/General/{Name}/{Type}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Name}", &self.name.to_string_or_empty())
            .replace("{Type}", &self.r#type.to_string_or_empty());

        Cow::Owned(path)
    }
}
