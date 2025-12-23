use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsCapabilities {
    pub params: PostSessionsCapabilitiesParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostSessionsCapabilitiesParams {
    #[doc = "Session Id"]
    #[serde(rename = "Id")]
    pub id: String,
    #[doc = "A list of playable media types, comma delimited. Audio, Video, Book, Game, Photo."]
    #[serde(rename = "PlayableMediaTypes")]
    pub playable_media_types: String,
    #[doc = "A list of supported remote control commands, comma delimited"]
    #[serde(rename = "SupportedCommands")]
    pub supported_commands: String,
    #[doc = "Determines whether media can be played remotely."]
    #[serde(rename = "SupportsMediaControl")]
    pub supports_media_control: bool,
    #[doc = "Determines whether sync is supported."]
    #[serde(rename = "SupportsSync")]
    pub supports_sync: bool,
    #[doc = "Determines whether the device supports a unique identifier."]
    #[serde(rename = "SupportsPersistentIdentifier")]
    pub supports_persistent_identifier: bool,
}

impl Request for PostSessionsCapabilities {
    type Response = ();

    type Body = ();

    type Params = PostSessionsCapabilitiesParams;

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Sessions/Capabilities";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
