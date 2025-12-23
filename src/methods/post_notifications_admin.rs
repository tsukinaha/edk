use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostNotificationsAdmin {
    pub params: PostNotificationsAdminParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostNotificationsAdminParams {
    #[doc = "The notification's name"]
    #[serde(rename = "Name")]
    pub name: String,
    #[doc = "The notification's description"]
    #[serde(rename = "Description")]
    pub description: String,
    #[doc = "The notification's image url"]
    #[serde(rename = "ImageUrl")]
    pub image_url: String,
    #[doc = "The notification's info url"]
    #[serde(rename = "Url")]
    pub url: String,
    #[doc = "The notification level"]
    #[serde(rename = "Level")]
    pub level: String,
}

impl Request for PostNotificationsAdmin {
    type Response = ();

    type Body = ();

    type Params = PostNotificationsAdminParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Notifications/Admin";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
