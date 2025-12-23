use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDisplaypreferencesByDisplaypreferencesid {
    #[doc = "DisplayPreferences Id"]
    pub display_preferences_id: String,
    pub body: DisplayPreferences,
    pub params: PostDisplaypreferencesByDisplaypreferencesidParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostDisplaypreferencesByDisplaypreferencesidParams {
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
}

impl Request for PostDisplaypreferencesByDisplaypreferencesid {
    type Response = ();

    type Body = DisplayPreferences;

    type Params = PostDisplaypreferencesByDisplaypreferencesidParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/DisplayPreferences/{DisplayPreferencesId}";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace(
            "{DisplayPreferencesId}",
            &self.display_preferences_id.to_string_or_empty(),
        );

        Cow::Owned(path)
    }
}
