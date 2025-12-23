use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetItemsByIdExternalidinfos {
    #[doc = "Item Id"]
    pub id: String,
}

impl Request for GetItemsByIdExternalidinfos {
    type Response = Vec<ExternalIdInfo>;

    type Body = ();

    type Params = ();

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Items/{Id}/ExternalIdInfos";

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
