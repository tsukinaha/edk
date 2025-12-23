use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridItemsLatest {
    #[doc = "User Id"]
    pub user_id: String,
    pub params: GetUsersByUseridItemsLatestParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetUsersByUseridItemsLatestParams {
    #[doc = "Limit"]
    #[serde(rename = "Limit")]
    pub limit: i32,
    #[doc = "Specify this to localize the search to a specific item or folder. Omit to use the root"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Filter by items that are folders, or not."]
    #[serde(rename = "IsFolder")]
    pub is_folder: Option<bool>,
    #[doc = "Filter by items that are played, or not."]
    #[serde(rename = "IsPlayed")]
    pub is_played: Option<bool>,
    #[doc = "Whether or not to group items into a parent container."]
    #[serde(rename = "GroupItems")]
    pub group_items: bool,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
}

impl Request for GetUsersByUseridItemsLatest {
    type Response = Vec<BaseItemDto>;

    type Body = ();

    type Params = GetUsersByUseridItemsLatestParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Users/{UserId}/Items/Latest";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH.replace("{UserId}", &self.user_id.to_string_or_empty());

        Cow::Owned(path)
    }
}
