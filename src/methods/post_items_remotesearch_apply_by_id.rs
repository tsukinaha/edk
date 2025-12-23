use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchApplyById {
    #[doc = "The item id"]
    pub id: String,
    pub body: RemoteSearchResult,
    pub params: PostItemsRemotesearchApplyByIdParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchApplyByIdParams {
    #[doc = "Whether or not to replace all images"]
    #[serde(rename = "ReplaceAllImages")]
    pub replace_all_images: bool,
}

impl Request for PostItemsRemotesearchApplyById {
    type Response = ();

    type Body = RemoteSearchResult;

    type Params = PostItemsRemotesearchApplyByIdParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Apply/{Id}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
