use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[doc = "No authentication required"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdHlsByPlaylistidBySegmentidBySegmentcontainer {
    pub playlist_id: String,
    #[doc = "SegmentId"]
    pub segment_id: String,
    #[doc = "SegmentContainer"]
    pub segment_container: String,
    #[doc = "Item Id"]
    pub id: String,
    pub params: GetVideosByIdHlsByPlaylistidBySegmentidBySegmentcontainerParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetVideosByIdHlsByPlaylistidBySegmentidBySegmentcontainerParams {
    #[doc = "Optional. The dlna device profile id to utilize."]
    #[serde(rename = "DeviceProfileId")]
    pub device_profile_id: String,
    #[doc = "The device id of the client requesting. Used to stop encoding processes when needed."]
    #[serde(rename = "DeviceId")]
    pub device_id: String,
    #[doc = "Container"]
    #[serde(rename = "Container")]
    pub container: String,
    #[doc = "Optional. Specify a audio codec to encode to, e.g. mp3. If omitted the server will auto-select using the url's extension. Options: aac, mp3, vorbis, wma."]
    #[serde(rename = "AudioCodec")]
    pub audio_codec: String,
    #[doc = "Whether or not to allow automatic stream copy if requested values match the original source. Defaults to true."]
    #[serde(rename = "EnableAutoStreamCopy")]
    pub enable_auto_stream_copy: bool,
    #[doc = "Optional. Specify a specific audio sample rate, e.g. 44100"]
    #[serde(rename = "AudioSampleRate")]
    pub audio_sample_rate: Option<i32>,
    #[doc = "Optional. Specify an audio bitrate to encode to, e.g. 128000. If omitted this will be left to encoder defaults."]
    #[serde(rename = "AudioBitRate")]
    pub audio_bit_rate: Option<i32>,
    #[doc = "Optional. Specify a specific number of audio channels to encode to, e.g. 2"]
    #[serde(rename = "AudioChannels")]
    pub audio_channels: Option<i32>,
    #[doc = "Optional. Specify a maximum number of audio channels to encode to, e.g. 2"]
    #[serde(rename = "MaxAudioChannels")]
    pub max_audio_channels: Option<i32>,
    #[doc = "Optional. If true, the original file will be streamed statically without any encoding. Use either no url extension or the original file extension. true/false"]
    #[serde(rename = "Static")]
    pub r#static: bool,
    #[doc = "Optional. Specify a specific h264 profile, e.g. main, baseline, high."]
    #[serde(rename = "Profile")]
    pub profile: String,
    #[doc = "Optional. Specify a level for the h264 profile, e.g. 3, 3.1."]
    #[serde(rename = "Level")]
    pub level: String,
    #[doc = "Optional. A specific video framerate to encode to, e.g. 23.976. Generally this should be omitted unless the device has specific requirements."]
    #[serde(rename = "Framerate")]
    pub framerate: Option<f32>,
    #[doc = "Optional. A specific maximum video framerate to encode to, e.g. 23.976. Generally this should be omitted unless the device has specific requirements."]
    #[serde(rename = "MaxFramerate")]
    pub max_framerate: Option<f32>,
    #[doc = "Whether or not to copy timestamps when transcoding with an offset. Defaults to false."]
    #[serde(rename = "CopyTimestamps")]
    pub copy_timestamps: bool,
    #[doc = "Optional. Specify a starting offset, in ticks. 1 tick = 10000 ms"]
    #[serde(rename = "StartTimeTicks")]
    pub start_time_ticks: Option<i64>,
    #[doc = "Optional. The fixed horizontal resolution of the encoded video."]
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[doc = "Optional. The fixed vertical resolution of the encoded video."]
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[doc = "Optional. The maximum horizontal resolution of the encoded video."]
    #[serde(rename = "MaxWidth")]
    pub max_width: Option<i32>,
    #[doc = "Optional. The maximum vertical resolution of the encoded video."]
    #[serde(rename = "MaxHeight")]
    pub max_height: Option<i32>,
    #[doc = "Optional. Specify a video bitrate to encode to, e.g. 500000. If omitted this will be left to encoder defaults."]
    #[serde(rename = "VideoBitRate")]
    pub video_bit_rate: Option<i32>,
    #[doc = "Optional. The index of the subtitle stream to use. If omitted no subtitles will be used."]
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[doc = "Optional. Specify the subtitle delivery method."]
    #[serde(rename = "SubtitleMethod")]
    pub subtitle_method: String,
    #[doc = "Optional."]
    #[serde(rename = "MaxRefFrames")]
    pub max_ref_frames: Option<i32>,
    #[doc = "Optional."]
    #[serde(rename = "MaxVideoBitDepth")]
    pub max_video_bit_depth: Option<i32>,
    #[doc = "Optional. Specify a video codec to encode to, e.g. h264. If omitted the server will auto-select using the url's extension. Options: h264, mpeg4, theora, vpx, wmv."]
    #[serde(rename = "VideoCodec")]
    pub video_codec: String,
    #[doc = "Optional. The index of the audio stream to use. If omitted the first audio stream will be used."]
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[doc = "Optional. The index of the video stream to use. If omitted the first video stream will be used."]
    #[serde(rename = "VideoStreamIndex")]
    pub video_stream_index: Option<i32>,
}

impl Request for GetVideosByIdHlsByPlaylistidBySegmentidBySegmentcontainer {
    type Response = ();

    type Body = ();

    type Params = GetVideosByIdHlsByPlaylistidBySegmentidBySegmentcontainerParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/Videos/{Id}/hls/{PlaylistId}/{SegmentId}.{SegmentContainer}";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }

    fn path(&self) -> Cow<'static, str> {

        let path = Self::PATH
            .replace("{PlaylistId}", &self.playlist_id.to_string_or_empty())
            .replace("{SegmentId}", &self.segment_id.to_string_or_empty())
            .replace(
                "{SegmentContainer}",
                &self.segment_container.to_string_or_empty(),
            )
            .replace("{Id}", &self.id.to_string_or_empty());

        Cow::Owned(path)
    }
}
