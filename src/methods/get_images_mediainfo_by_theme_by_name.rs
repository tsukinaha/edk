use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetImagesMediainfoByThemeByName {
    #[doc = "The name of the image"]
    pub name: String,
    #[doc = "The theme to get the image from"]
    pub theme: String,
}

impl Request for GetImagesMediainfoByThemeByName {
    type Response = ();

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Images/MediaInfo/{Theme}/{Name}";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{Name}", &self.name.to_string_or_empty())
            .replace("{Theme}", &self.theme.to_string_or_empty());

        Cow::Owned(path)
    }
}
