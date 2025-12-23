use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsSeries {
    pub params: GetLivetvRecordingsSeriesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsSeriesParams {
    #[doc = "Optional filter by channel id."]
    #[serde(rename = "ChannelId")]
    pub channel_id: String,
    #[doc = "Optional filter by user and attach user data."]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional filter by recording group."]
    #[serde(rename = "GroupId")]
    pub group_id: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "Optional filter by recording status."]
    #[serde(rename = "Status")]
    pub status: String,
    #[doc = "Optional filter by recordings that are in progress, or not."]
    #[serde(rename = "IsInProgress")]
    pub is_in_progress: Option<bool>,
    #[doc = "Optional filter by recordings belonging to a series timer"]
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: String,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
}

impl Request for GetLivetvRecordingsSeries {
    type Response = QueryResultBaseItemDto;

    type Body = ();

    type Params = GetLivetvRecordingsSeriesParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Recordings/Series";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
