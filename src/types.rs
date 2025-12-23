use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultBaseItemDto {
    #[serde(rename = "Items")]
    pub items: Option<Vec<BaseItemDto>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct BaseItemDto {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "OriginalTitle")]
    pub original_title: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Etag")]
    pub etag: Option<String>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
    #[serde(rename = "DateCreated")]
    pub date_created: Option<String>,
    #[serde(rename = "ExtraType")]
    pub extra_type: Option<String>,
    #[serde(rename = "AirsBeforeSeasonNumber")]
    pub airs_before_season_number: Option<i32>,
    #[serde(rename = "AirsAfterSeasonNumber")]
    pub airs_after_season_number: Option<i32>,
    #[serde(rename = "AirsBeforeEpisodeNumber")]
    pub airs_before_episode_number: Option<i32>,
    #[serde(rename = "DisplaySpecialsWithSeasons")]
    pub display_specials_with_seasons: Option<bool>,
    #[serde(rename = "CanDelete")]
    pub can_delete: Option<bool>,
    #[serde(rename = "CanDownload")]
    pub can_download: Option<bool>,
    #[serde(rename = "HasSubtitles")]
    pub has_subtitles: Option<bool>,
    #[serde(rename = "SupportsResume")]
    pub supports_resume: Option<bool>,
    #[serde(rename = "PreferredMetadataLanguage")]
    pub preferred_metadata_language: Option<String>,
    #[serde(rename = "PreferredMetadataCountryCode")]
    pub preferred_metadata_country_code: Option<String>,
    #[serde(rename = "SupportsSync")]
    pub supports_sync: Option<bool>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "SortName")]
    pub sort_name: Option<String>,
    #[serde(rename = "ForcedSortName")]
    pub forced_sort_name: Option<String>,
    #[serde(rename = "Video3DFormat")]
    pub video3_d_format: Option<String>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "ExternalUrls")]
    pub external_urls: Option<Vec<ExternalUrl>>,
    #[serde(rename = "MediaSources")]
    pub media_sources: Option<Vec<MediaSourceInfo>>,
    #[serde(rename = "CriticRating")]
    pub critic_rating: Option<f32>,
    #[serde(rename = "GameSystemId")]
    pub game_system_id: Option<i64>,
    #[serde(rename = "GameSystem")]
    pub game_system: Option<String>,
    #[serde(rename = "ProductionLocations")]
    pub production_locations: Option<Vec<String>>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "OfficialRating")]
    pub official_rating: Option<String>,
    #[serde(rename = "CustomRating")]
    pub custom_rating: Option<String>,
    #[serde(rename = "ChannelId")]
    pub channel_id: Option<String>,
    #[serde(rename = "ChannelName")]
    pub channel_name: Option<String>,
    #[serde(rename = "Overview")]
    pub overview: Option<String>,
    #[serde(rename = "Taglines")]
    pub taglines: Option<Vec<String>>,
    #[serde(rename = "Genres")]
    pub genres: Option<Vec<String>>,
    #[serde(rename = "CommunityRating")]
    pub community_rating: Option<f32>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "PlayAccess")]
    pub play_access: Option<String>,
    #[serde(rename = "AspectRatio")]
    pub aspect_ratio: Option<String>,
    #[serde(rename = "ProductionYear")]
    pub production_year: Option<i32>,
    #[serde(rename = "Number")]
    pub number: Option<String>,
    #[serde(rename = "ChannelNumber")]
    pub channel_number: Option<String>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "IndexNumberEnd")]
    pub index_number_end: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "RemoteTrailers")]
    pub remote_trailers: Option<Vec<MediaUrl>>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "IsFolder")]
    pub is_folder: Option<bool>,
    #[serde(rename = "ParentId")]
    pub parent_id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "People")]
    pub people: Option<Vec<BaseItemPerson>>,
    #[serde(rename = "Studios")]
    pub studios: Option<Vec<NameLongIdPair>>,
    #[serde(rename = "GenreItems")]
    pub genre_items: Option<Vec<NameLongIdPair>>,
    #[serde(rename = "ParentLogoItemId")]
    pub parent_logo_item_id: Option<String>,
    #[serde(rename = "ParentBackdropItemId")]
    pub parent_backdrop_item_id: Option<String>,
    #[serde(rename = "ParentBackdropImageTags")]
    pub parent_backdrop_image_tags: Option<Vec<String>>,
    #[serde(rename = "LocalTrailerCount")]
    pub local_trailer_count: Option<i32>,
    #[serde(rename = "UserData")]
    pub user_data: Option<UserItemDataDto>,
    #[serde(rename = "RecursiveItemCount")]
    pub recursive_item_count: Option<i32>,
    #[serde(rename = "ChildCount")]
    pub child_count: Option<i32>,
    #[serde(rename = "SeriesName")]
    pub series_name: Option<String>,
    #[serde(rename = "SeriesId")]
    pub series_id: Option<String>,
    #[serde(rename = "SeasonId")]
    pub season_id: Option<String>,
    #[serde(rename = "SpecialFeatureCount")]
    pub special_feature_count: Option<i32>,
    #[serde(rename = "DisplayPreferencesId")]
    pub display_preferences_id: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "AirTime")]
    pub air_time: Option<String>,
    #[serde(rename = "AirDays")]
    pub air_days: Option<Vec<String>>,
    #[serde(rename = "Tags")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "PrimaryImageAspectRatio")]
    pub primary_image_aspect_ratio: Option<f64>,
    #[serde(rename = "Artists")]
    pub artists: Option<Vec<String>>,
    #[serde(rename = "ArtistItems")]
    pub artist_items: Option<Vec<NameIdPair>>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "CollectionType")]
    pub collection_type: Option<String>,
    #[serde(rename = "DisplayOrder")]
    pub display_order: Option<String>,
    #[serde(rename = "AlbumId")]
    pub album_id: Option<String>,
    #[serde(rename = "AlbumPrimaryImageTag")]
    pub album_primary_image_tag: Option<String>,
    #[serde(rename = "SeriesPrimaryImageTag")]
    pub series_primary_image_tag: Option<String>,
    #[serde(rename = "AlbumArtist")]
    pub album_artist: Option<String>,
    #[serde(rename = "AlbumArtists")]
    pub album_artists: Option<Vec<NameIdPair>>,
    #[serde(rename = "SeasonName")]
    pub season_name: Option<String>,
    #[serde(rename = "MediaStreams")]
    pub media_streams: Option<Vec<MediaStream>>,
    #[serde(rename = "PartCount")]
    pub part_count: Option<i32>,
    #[serde(rename = "ImageTags")]
    pub image_tags: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "BackdropImageTags")]
    pub backdrop_image_tags: Option<Vec<String>>,
    #[serde(rename = "ParentLogoImageTag")]
    pub parent_logo_image_tag: Option<String>,
    #[serde(rename = "ParentArtItemId")]
    pub parent_art_item_id: Option<String>,
    #[serde(rename = "ParentArtImageTag")]
    pub parent_art_image_tag: Option<String>,
    #[serde(rename = "SeriesThumbImageTag")]
    pub series_thumb_image_tag: Option<String>,
    #[serde(rename = "SeriesStudio")]
    pub series_studio: Option<String>,
    #[serde(rename = "ParentThumbItemId")]
    pub parent_thumb_item_id: Option<String>,
    #[serde(rename = "ParentThumbImageTag")]
    pub parent_thumb_image_tag: Option<String>,
    #[serde(rename = "ParentPrimaryImageItemId")]
    pub parent_primary_image_item_id: Option<String>,
    #[serde(rename = "ParentPrimaryImageTag")]
    pub parent_primary_image_tag: Option<String>,
    #[serde(rename = "Chapters")]
    pub chapters: Option<Vec<ChapterInfo>>,
    #[serde(rename = "LocationType")]
    pub location_type: Option<String>,
    #[serde(rename = "MediaType")]
    pub media_type: Option<String>,
    #[serde(rename = "EndDate")]
    pub end_date: Option<String>,
    #[serde(rename = "LockedFields")]
    pub locked_fields: Option<Vec<String>>,
    #[serde(rename = "LockData")]
    pub lock_data: Option<bool>,
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "CameraMake")]
    pub camera_make: Option<String>,
    #[serde(rename = "CameraModel")]
    pub camera_model: Option<String>,
    #[serde(rename = "Software")]
    pub software: Option<String>,
    #[serde(rename = "ExposureTime")]
    pub exposure_time: Option<f64>,
    #[serde(rename = "FocalLength")]
    pub focal_length: Option<f64>,
    #[serde(rename = "ImageOrientation")]
    pub image_orientation: Option<String>,
    #[serde(rename = "Aperture")]
    pub aperture: Option<f64>,
    #[serde(rename = "ShutterSpeed")]
    pub shutter_speed: Option<f64>,
    #[serde(rename = "Latitude")]
    pub latitude: Option<f64>,
    #[serde(rename = "Longitude")]
    pub longitude: Option<f64>,
    #[serde(rename = "Altitude")]
    pub altitude: Option<f64>,
    #[serde(rename = "IsoSpeedRating")]
    pub iso_speed_rating: Option<i32>,
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: Option<String>,
    #[serde(rename = "ChannelPrimaryImageTag")]
    pub channel_primary_image_tag: Option<String>,
    #[serde(rename = "StartDate")]
    pub start_date: Option<String>,
    #[serde(rename = "CompletionPercentage")]
    pub completion_percentage: Option<f64>,
    #[serde(rename = "IsRepeat")]
    pub is_repeat: Option<bool>,
    #[serde(rename = "IsNew")]
    pub is_new: Option<bool>,
    #[serde(rename = "EpisodeTitle")]
    pub episode_title: Option<String>,
    #[serde(rename = "IsMovie")]
    pub is_movie: Option<bool>,
    #[serde(rename = "IsSports")]
    pub is_sports: Option<bool>,
    #[serde(rename = "IsSeries")]
    pub is_series: Option<bool>,
    #[serde(rename = "IsLive")]
    pub is_live: Option<bool>,
    #[serde(rename = "IsNews")]
    pub is_news: Option<bool>,
    #[serde(rename = "IsKids")]
    pub is_kids: Option<bool>,
    #[serde(rename = "IsPremiere")]
    pub is_premiere: Option<bool>,
    #[serde(rename = "TimerId")]
    pub timer_id: Option<String>,
    #[serde(rename = "CurrentProgram")]
    pub current_program: Option<Box<BaseItemDto>>,
    #[serde(rename = "MovieCount")]
    pub movie_count: Option<i32>,
    #[serde(rename = "SeriesCount")]
    pub series_count: Option<i32>,
    #[serde(rename = "AlbumCount")]
    pub album_count: Option<i32>,
    #[serde(rename = "SongCount")]
    pub song_count: Option<i32>,
    #[serde(rename = "MusicVideoCount")]
    pub music_video_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ExternalUrl {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Url")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaSourceInfo {
    #[serde(rename = "Protocol")]
    pub protocol: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "EncoderPath")]
    pub encoder_path: Option<String>,
    #[serde(rename = "EncoderProtocol")]
    pub encoder_protocol: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "Size")]
    pub size: Option<i64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "IsRemote")]
    pub is_remote: Option<bool>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "SupportsTranscoding")]
    pub supports_transcoding: Option<bool>,
    #[serde(rename = "SupportsDirectStream")]
    pub supports_direct_stream: Option<bool>,
    #[serde(rename = "SupportsDirectPlay")]
    pub supports_direct_play: Option<bool>,
    #[serde(rename = "IsInfiniteStream")]
    pub is_infinite_stream: Option<bool>,
    #[serde(rename = "RequiresOpening")]
    pub requires_opening: Option<bool>,
    #[serde(rename = "OpenToken")]
    pub open_token: Option<String>,
    #[serde(rename = "RequiresClosing")]
    pub requires_closing: Option<bool>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: Option<String>,
    #[serde(rename = "BufferMs")]
    pub buffer_ms: Option<i32>,
    #[serde(rename = "RequiresLooping")]
    pub requires_looping: Option<bool>,
    #[serde(rename = "SupportsProbing")]
    pub supports_probing: Option<bool>,
    #[serde(rename = "Video3DFormat")]
    pub video3_d_format: Option<String>,
    #[serde(rename = "MediaStreams")]
    pub media_streams: Option<Vec<MediaStream>>,
    #[serde(rename = "Formats")]
    pub formats: Option<Vec<String>>,
    #[serde(rename = "Bitrate")]
    pub bitrate: Option<i32>,
    #[serde(rename = "Timestamp")]
    pub timestamp: Option<String>,
    #[serde(rename = "RequiredHttpHeaders")]
    pub required_http_headers: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "TranscodingUrl")]
    pub transcoding_url: Option<String>,
    #[serde(rename = "TranscodingSubProtocol")]
    pub transcoding_sub_protocol: Option<String>,
    #[serde(rename = "TranscodingContainer")]
    pub transcoding_container: Option<String>,
    #[serde(rename = "AnalyzeDurationMs")]
    pub analyze_duration_ms: Option<i32>,
    #[serde(rename = "ReadAtNativeFramerate")]
    pub read_at_native_framerate: Option<bool>,
    #[serde(rename = "DefaultAudioStreamIndex")]
    pub default_audio_stream_index: Option<i32>,
    #[serde(rename = "DefaultSubtitleStreamIndex")]
    pub default_subtitle_stream_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaStream {
    #[serde(rename = "Codec")]
    pub codec: Option<String>,
    #[serde(rename = "CodecTag")]
    pub codec_tag: Option<String>,
    #[serde(rename = "Language")]
    pub language: Option<String>,
    #[serde(rename = "ColorTransfer")]
    pub color_transfer: Option<String>,
    #[serde(rename = "ColorPrimaries")]
    pub color_primaries: Option<String>,
    #[serde(rename = "ColorSpace")]
    pub color_space: Option<String>,
    #[serde(rename = "Comment")]
    pub comment: Option<String>,
    #[serde(rename = "TimeBase")]
    pub time_base: Option<String>,
    #[serde(rename = "CodecTimeBase")]
    pub codec_time_base: Option<String>,
    #[serde(rename = "Title")]
    pub title: Option<String>,
    #[serde(rename = "Extradata")]
    pub extradata: Option<String>,
    #[serde(rename = "VideoRange")]
    pub video_range: Option<String>,
    #[serde(rename = "DisplayTitle")]
    pub display_title: Option<String>,
    #[serde(rename = "DisplayLanguage")]
    pub display_language: Option<String>,
    #[serde(rename = "NalLengthSize")]
    pub nal_length_size: Option<String>,
    #[serde(rename = "IsInterlaced")]
    pub is_interlaced: Option<bool>,
    #[serde(rename = "IsAVC")]
    pub is_avc: Option<bool>,
    #[serde(rename = "ChannelLayout")]
    pub channel_layout: Option<String>,
    #[serde(rename = "BitRate")]
    pub bit_rate: Option<i32>,
    #[serde(rename = "BitDepth")]
    pub bit_depth: Option<i32>,
    #[serde(rename = "RefFrames")]
    pub ref_frames: Option<i32>,
    #[serde(rename = "PacketLength")]
    pub packet_length: Option<i32>,
    #[serde(rename = "Channels")]
    pub channels: Option<i32>,
    #[serde(rename = "SampleRate")]
    pub sample_rate: Option<i32>,
    #[serde(rename = "IsDefault")]
    pub is_default: Option<bool>,
    #[serde(rename = "IsForced")]
    pub is_forced: Option<bool>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "AverageFrameRate")]
    pub average_frame_rate: Option<f32>,
    #[serde(rename = "RealFrameRate")]
    pub real_frame_rate: Option<f32>,
    #[serde(rename = "Profile")]
    pub profile: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "AspectRatio")]
    pub aspect_ratio: Option<String>,
    #[serde(rename = "Index")]
    pub index: Option<i32>,
    #[serde(rename = "Score")]
    pub score: Option<i32>,
    #[serde(rename = "IsExternal")]
    pub is_external: Option<bool>,
    #[serde(rename = "DeliveryMethod")]
    pub delivery_method: Option<String>,
    #[serde(rename = "DeliveryUrl")]
    pub delivery_url: Option<String>,
    #[serde(rename = "IsExternalUrl")]
    pub is_external_url: Option<bool>,
    #[serde(rename = "IsTextSubtitleStream")]
    pub is_text_subtitle_stream: Option<bool>,
    #[serde(rename = "SupportsExternalStream")]
    pub supports_external_stream: Option<bool>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "PixelFormat")]
    pub pixel_format: Option<String>,
    #[serde(rename = "Level")]
    pub level: Option<f64>,
    #[serde(rename = "IsAnamorphic")]
    pub is_anamorphic: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaUrl {
    #[serde(rename = "Url")]
    pub url: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct BaseItemPerson {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Role")]
    pub role: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "PrimaryImageTag")]
    pub primary_image_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NameLongIdPair {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UserItemDataDto {
    #[serde(rename = "Rating")]
    pub rating: Option<f64>,
    #[serde(rename = "PlayedPercentage")]
    pub played_percentage: Option<f64>,
    #[serde(rename = "UnplayedItemCount")]
    pub unplayed_item_count: Option<i32>,
    #[serde(rename = "PlaybackPositionTicks")]
    pub playback_position_ticks: Option<i64>,
    #[serde(rename = "PlayCount")]
    pub play_count: Option<i32>,
    #[serde(rename = "IsFavorite")]
    pub is_favorite: Option<bool>,
    #[serde(rename = "Likes")]
    pub likes: Option<bool>,
    #[serde(rename = "LastPlayedDate")]
    pub last_played_date: Option<String>,
    #[serde(rename = "Played")]
    pub played: Option<bool>,
    #[serde(rename = "Key")]
    pub key: Option<String>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NameIdPair {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ChapterInfo {
    #[serde(rename = "StartPositionTicks")]
    pub start_position_ticks: Option<i64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "ImageTag")]
    pub image_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultUserLibraryTagItem {
    #[serde(rename = "Items")]
    pub items: Option<Vec<UserLibraryTagItem>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UserLibraryTagItem {
    #[serde(rename = "Name")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct CollectionsCollectionCreationResult {
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultDevicesDeviceInfo {
    #[serde(rename = "Items")]
    pub items: Option<Vec<DevicesDeviceInfo>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DevicesDeviceInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "LastUserName")]
    pub last_user_name: Option<String>,
    #[serde(rename = "AppName")]
    pub app_name: Option<String>,
    #[serde(rename = "AppVersion")]
    pub app_version: Option<String>,
    #[serde(rename = "LastUserId")]
    pub last_user_id: Option<String>,
    #[serde(rename = "DateLastActivity")]
    pub date_last_activity: Option<String>,
    #[serde(rename = "IconUrl")]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultUserLibraryOfficialRatingItem {
    #[serde(rename = "Items")]
    pub items: Option<Vec<UserLibraryOfficialRatingItem>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UserLibraryOfficialRatingItem {
    #[serde(rename = "Name")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UpdatesPackageInfo {
    pub id: Option<String>,
    pub name: Option<String>,
    #[serde(rename = "shortDescription")]
    pub short_description: Option<String>,
    pub overview: Option<String>,
    #[serde(rename = "isPremium")]
    pub is_premium: Option<bool>,
    pub adult: Option<bool>,
    #[serde(rename = "richDescUrl")]
    pub rich_desc_url: Option<String>,
    #[serde(rename = "thumbImage")]
    pub thumb_image: Option<String>,
    #[serde(rename = "previewImage")]
    pub preview_image: Option<String>,
    pub r#type: Option<String>,
    #[serde(rename = "targetFilename")]
    pub target_filename: Option<String>,
    pub owner: Option<String>,
    pub category: Option<String>,
    #[serde(rename = "tileColor")]
    pub tile_color: Option<String>,
    #[serde(rename = "featureId")]
    pub feature_id: Option<String>,
    #[serde(rename = "regInfo")]
    pub reg_info: Option<String>,
    pub price: Option<f32>,
    #[serde(rename = "targetSystem")]
    pub target_system: Option<String>,
    pub guid: Option<String>,
    #[serde(rename = "totalRatings")]
    pub total_ratings: Option<i32>,
    #[serde(rename = "avgRating")]
    pub avg_rating: Option<f32>,
    #[serde(rename = "isRegistered")]
    pub is_registered: Option<bool>,
    #[serde(rename = "expDate")]
    pub exp_date: Option<String>,
    pub versions: Option<Vec<UpdatesPackageVersionInfo>>,
    #[serde(rename = "enableInAppStore")]
    pub enable_in_app_store: Option<bool>,
    pub installs: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UpdatesPackageVersionInfo {
    pub name: Option<String>,
    pub guid: Option<String>,
    #[serde(rename = "versionStr")]
    pub version_str: Option<String>,
    pub classification: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "requiredVersionStr")]
    pub required_version_str: Option<String>,
    #[serde(rename = "sourceUrl")]
    pub source_url: Option<String>,
    pub checksum: Option<String>,
    #[serde(rename = "targetFilename")]
    pub target_filename: Option<String>,
    #[serde(rename = "infoUrl")]
    pub info_url: Option<String>,
    pub runtimes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaylistsPlaylistCreationResult {
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PluginsPluginInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "ConfigurationFileName")]
    pub configuration_file_name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ImageTag")]
    pub image_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct TasksTaskInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "State")]
    pub state: Option<String>,
    #[serde(rename = "CurrentProgressPercentage")]
    pub current_progress_percentage: Option<f64>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "LastExecutionResult")]
    pub last_execution_result: Option<TasksTaskResult>,
    #[serde(rename = "Triggers")]
    pub triggers: Option<Vec<TasksTaskTriggerInfo>>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Category")]
    pub category: Option<String>,
    #[serde(rename = "IsHidden")]
    pub is_hidden: Option<bool>,
    #[serde(rename = "Key")]
    pub key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct TasksTaskResult {
    #[serde(rename = "StartTimeUtc")]
    pub start_time_utc: Option<String>,
    #[serde(rename = "EndTimeUtc")]
    pub end_time_utc: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Key")]
    pub key: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ErrorMessage")]
    pub error_message: Option<String>,
    #[serde(rename = "LongErrorMessage")]
    pub long_error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct TasksTaskTriggerInfo {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "TimeOfDayTicks")]
    pub time_of_day_ticks: Option<i64>,
    #[serde(rename = "IntervalTicks")]
    pub interval_ticks: Option<i64>,
    #[serde(rename = "SystemEvent")]
    pub system_event: Option<String>,
    #[serde(rename = "DayOfWeek")]
    pub day_of_week: Option<String>,
    #[serde(rename = "MaxRuntimeTicks")]
    pub max_runtime_ticks: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SessionSessionInfo {
    #[serde(rename = "PlayState")]
    pub play_state: Option<PlayerStateInfo>,
    #[serde(rename = "AdditionalUsers")]
    pub additional_users: Option<Vec<SessionUserInfo>>,
    #[serde(rename = "Capabilities")]
    pub capabilities: Option<ClientCapabilities>,
    #[serde(rename = "RemoteEndPoint")]
    pub remote_end_point: Option<String>,
    #[serde(rename = "PlayableMediaTypes")]
    pub playable_media_types: Option<Vec<String>>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "UserName")]
    pub user_name: Option<String>,
    #[serde(rename = "UserPrimaryImageTag")]
    pub user_primary_image_tag: Option<String>,
    #[serde(rename = "Client")]
    pub client: Option<String>,
    #[serde(rename = "LastActivityDate")]
    pub last_activity_date: Option<String>,
    #[serde(rename = "DeviceName")]
    pub device_name: Option<String>,
    #[serde(rename = "DeviceType")]
    pub device_type: Option<String>,
    #[serde(rename = "NowPlayingItem")]
    pub now_playing_item: Option<BaseItemDto>,
    #[serde(rename = "DeviceId")]
    pub device_id: Option<String>,
    #[serde(rename = "ApplicationVersion")]
    pub application_version: Option<String>,
    #[serde(rename = "AppIconUrl")]
    pub app_icon_url: Option<String>,
    #[serde(rename = "SupportedCommands")]
    pub supported_commands: Option<Vec<String>>,
    #[serde(rename = "TranscodingInfo")]
    pub transcoding_info: Option<TranscodingInfo>,
    #[serde(rename = "SupportsRemoteControl")]
    pub supports_remote_control: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlayerStateInfo {
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "CanSeek")]
    pub can_seek: Option<bool>,
    #[serde(rename = "IsPaused")]
    pub is_paused: Option<bool>,
    #[serde(rename = "IsMuted")]
    pub is_muted: Option<bool>,
    #[serde(rename = "VolumeLevel")]
    pub volume_level: Option<i32>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "PlayMethod")]
    pub play_method: Option<String>,
    #[serde(rename = "RepeatMode")]
    pub repeat_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SessionUserInfo {
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "UserName")]
    pub user_name: Option<String>,
    #[serde(rename = "UserInternalId")]
    pub user_internal_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ClientCapabilities {
    #[serde(rename = "PlayableMediaTypes")]
    pub playable_media_types: Option<Vec<String>>,
    #[serde(rename = "SupportedCommands")]
    pub supported_commands: Option<Vec<String>>,
    #[serde(rename = "SupportsMediaControl")]
    pub supports_media_control: Option<bool>,
    #[serde(rename = "PushToken")]
    pub push_token: Option<String>,
    #[serde(rename = "PushTokenType")]
    pub push_token_type: Option<String>,
    #[serde(rename = "SupportsPersistentIdentifier")]
    pub supports_persistent_identifier: Option<bool>,
    #[serde(rename = "SupportsSync")]
    pub supports_sync: Option<bool>,
    #[serde(rename = "DeviceProfile")]
    pub device_profile: Option<DlnaDeviceProfile>,
    #[serde(rename = "IconUrl")]
    pub icon_url: Option<String>,
    #[serde(rename = "AppId")]
    pub app_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaDeviceProfile {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Identification")]
    pub identification: Option<DlnaDeviceIdentification>,
    #[serde(rename = "FriendlyName")]
    pub friendly_name: Option<String>,
    #[serde(rename = "Manufacturer")]
    pub manufacturer: Option<String>,
    #[serde(rename = "ManufacturerUrl")]
    pub manufacturer_url: Option<String>,
    #[serde(rename = "ModelName")]
    pub model_name: Option<String>,
    #[serde(rename = "ModelDescription")]
    pub model_description: Option<String>,
    #[serde(rename = "ModelNumber")]
    pub model_number: Option<String>,
    #[serde(rename = "ModelUrl")]
    pub model_url: Option<String>,
    #[serde(rename = "SerialNumber")]
    pub serial_number: Option<String>,
    #[serde(rename = "EnableAlbumArtInDidl")]
    pub enable_album_art_in_didl: Option<bool>,
    #[serde(rename = "EnableSingleAlbumArtLimit")]
    pub enable_single_album_art_limit: Option<bool>,
    #[serde(rename = "EnableSingleSubtitleLimit")]
    pub enable_single_subtitle_limit: Option<bool>,
    #[serde(rename = "SupportedMediaTypes")]
    pub supported_media_types: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "AlbumArtPn")]
    pub album_art_pn: Option<String>,
    #[serde(rename = "MaxAlbumArtWidth")]
    pub max_album_art_width: Option<i32>,
    #[serde(rename = "MaxAlbumArtHeight")]
    pub max_album_art_height: Option<i32>,
    #[serde(rename = "MaxIconWidth")]
    pub max_icon_width: Option<i32>,
    #[serde(rename = "MaxIconHeight")]
    pub max_icon_height: Option<i32>,
    #[serde(rename = "MaxStreamingBitrate")]
    pub max_streaming_bitrate: Option<i64>,
    #[serde(rename = "MaxStaticBitrate")]
    pub max_static_bitrate: Option<i64>,
    #[serde(rename = "MusicStreamingTranscodingBitrate")]
    pub music_streaming_transcoding_bitrate: Option<i32>,
    #[serde(rename = "MaxStaticMusicBitrate")]
    pub max_static_music_bitrate: Option<i32>,
    #[serde(rename = "SonyAggregationFlags")]
    pub sony_aggregation_flags: Option<String>,
    #[serde(rename = "ProtocolInfo")]
    pub protocol_info: Option<String>,
    #[serde(rename = "TimelineOffsetSeconds")]
    pub timeline_offset_seconds: Option<i32>,
    #[serde(rename = "RequiresPlainVideoItems")]
    pub requires_plain_video_items: Option<bool>,
    #[serde(rename = "RequiresPlainFolders")]
    pub requires_plain_folders: Option<bool>,
    #[serde(rename = "EnableMSMediaReceiverRegistrar")]
    pub enable_ms_media_receiver_registrar: Option<bool>,
    #[serde(rename = "IgnoreTranscodeByteRangeRequests")]
    pub ignore_transcode_byte_range_requests: Option<bool>,
    #[serde(rename = "XmlRootAttributes")]
    pub xml_root_attributes: Option<Vec<DlnaXmlAttribute>>,
    #[serde(rename = "DirectPlayProfiles")]
    pub direct_play_profiles: Option<Vec<DlnaDirectPlayProfile>>,
    #[serde(rename = "TranscodingProfiles")]
    pub transcoding_profiles: Option<Vec<DlnaTranscodingProfile>>,
    #[serde(rename = "ContainerProfiles")]
    pub container_profiles: Option<Vec<DlnaContainerProfile>>,
    #[serde(rename = "CodecProfiles")]
    pub codec_profiles: Option<Vec<DlnaCodecProfile>>,
    #[serde(rename = "ResponseProfiles")]
    pub response_profiles: Option<Vec<DlnaResponseProfile>>,
    #[serde(rename = "SubtitleProfiles")]
    pub subtitle_profiles: Option<Vec<DlnaSubtitleProfile>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaDeviceIdentification {
    #[serde(rename = "FriendlyName")]
    pub friendly_name: Option<String>,
    #[serde(rename = "ModelNumber")]
    pub model_number: Option<String>,
    #[serde(rename = "SerialNumber")]
    pub serial_number: Option<String>,
    #[serde(rename = "ModelName")]
    pub model_name: Option<String>,
    #[serde(rename = "ModelDescription")]
    pub model_description: Option<String>,
    #[serde(rename = "DeviceDescription")]
    pub device_description: Option<String>,
    #[serde(rename = "ModelUrl")]
    pub model_url: Option<String>,
    #[serde(rename = "Manufacturer")]
    pub manufacturer: Option<String>,
    #[serde(rename = "ManufacturerUrl")]
    pub manufacturer_url: Option<String>,
    #[serde(rename = "Headers")]
    pub headers: Option<Vec<DlnaHttpHeaderInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaHttpHeaderInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<String>,
    #[serde(rename = "Match")]
    pub r#match: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaXmlAttribute {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaDirectPlayProfile {
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "AudioCodec")]
    pub audio_codec: Option<String>,
    #[serde(rename = "VideoCodec")]
    pub video_codec: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaTranscodingProfile {
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "VideoCodec")]
    pub video_codec: Option<String>,
    #[serde(rename = "AudioCodec")]
    pub audio_codec: Option<String>,
    #[serde(rename = "Protocol")]
    pub protocol: Option<String>,
    #[serde(rename = "EstimateContentLength")]
    pub estimate_content_length: Option<bool>,
    #[serde(rename = "EnableMpegtsM2TsMode")]
    pub enable_mpegts_m2_ts_mode: Option<bool>,
    #[serde(rename = "TranscodeSeekInfo")]
    pub transcode_seek_info: Option<String>,
    #[serde(rename = "CopyTimestamps")]
    pub copy_timestamps: Option<bool>,
    #[serde(rename = "Context")]
    pub context: Option<String>,
    #[serde(rename = "MaxAudioChannels")]
    pub max_audio_channels: Option<String>,
    #[serde(rename = "MinSegments")]
    pub min_segments: Option<i32>,
    #[serde(rename = "SegmentLength")]
    pub segment_length: Option<i32>,
    #[serde(rename = "BreakOnNonKeyFrames")]
    pub break_on_non_key_frames: Option<bool>,
    #[serde(rename = "ManifestSubtitles")]
    pub manifest_subtitles: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaContainerProfile {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Conditions")]
    pub conditions: Option<Vec<DlnaProfileCondition>>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaProfileCondition {
    #[serde(rename = "Condition")]
    pub condition: Option<String>,
    #[serde(rename = "Property")]
    pub property: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<String>,
    #[serde(rename = "IsRequired")]
    pub is_required: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaCodecProfile {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Conditions")]
    pub conditions: Option<Vec<DlnaProfileCondition>>,
    #[serde(rename = "ApplyConditions")]
    pub apply_conditions: Option<Vec<DlnaProfileCondition>>,
    #[serde(rename = "Codec")]
    pub codec: Option<String>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaResponseProfile {
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "AudioCodec")]
    pub audio_codec: Option<String>,
    #[serde(rename = "VideoCodec")]
    pub video_codec: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "OrgPn")]
    pub org_pn: Option<String>,
    #[serde(rename = "MimeType")]
    pub mime_type: Option<String>,
    #[serde(rename = "Conditions")]
    pub conditions: Option<Vec<DlnaProfileCondition>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaSubtitleProfile {
    #[serde(rename = "Format")]
    pub format: Option<String>,
    #[serde(rename = "Method")]
    pub method: Option<String>,
    #[serde(rename = "DidlMode")]
    pub didl_mode: Option<String>,
    #[serde(rename = "Language")]
    pub language: Option<String>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct TranscodingInfo {
    #[serde(rename = "AudioCodec")]
    pub audio_codec: Option<String>,
    #[serde(rename = "VideoCodec")]
    pub video_codec: Option<String>,
    #[serde(rename = "Container")]
    pub container: Option<String>,
    #[serde(rename = "IsVideoDirect")]
    pub is_video_direct: Option<bool>,
    #[serde(rename = "IsAudioDirect")]
    pub is_audio_direct: Option<bool>,
    #[serde(rename = "Bitrate")]
    pub bitrate: Option<i32>,
    #[serde(rename = "Framerate")]
    pub framerate: Option<f32>,
    #[serde(rename = "CompletionPercentage")]
    pub completion_percentage: Option<f64>,
    #[serde(rename = "TranscodingPositionTicks")]
    pub transcoding_position_ticks: Option<f64>,
    #[serde(rename = "TranscodingStartPositionTicks")]
    pub transcoding_start_position_ticks: Option<f64>,
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "AudioChannels")]
    pub audio_channels: Option<i32>,
    #[serde(rename = "TranscodeReasons")]
    pub transcode_reasons: Option<Vec<String>>,
    #[serde(rename = "CurrentCpuUsage")]
    pub current_cpu_usage: Option<f64>,
    #[serde(rename = "AverageCpuUsage")]
    pub average_cpu_usage: Option<f64>,
    #[serde(rename = "CpuHistory")]
    pub cpu_history: Option<Vec<TupleDoubleDouble>>,
    #[serde(rename = "CurrentThrottle")]
    pub current_throttle: Option<i32>,
    #[serde(rename = "VideoDecoder")]
    pub video_decoder: Option<String>,
    #[serde(rename = "VideoDecoderIsHardware")]
    pub video_decoder_is_hardware: Option<bool>,
    #[serde(rename = "VideoDecoderMediaType")]
    pub video_decoder_media_type: Option<String>,
    #[serde(rename = "VideoDecoderHwAccel")]
    pub video_decoder_hw_accel: Option<String>,
    #[serde(rename = "VideoEncoder")]
    pub video_encoder: Option<String>,
    #[serde(rename = "VideoEncoderIsHardware")]
    pub video_encoder_is_hardware: Option<bool>,
    #[serde(rename = "VideoEncoderMediaType")]
    pub video_encoder_media_type: Option<String>,
    #[serde(rename = "VideoEncoderHwAccel")]
    pub video_encoder_hw_accel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct TupleDoubleDouble {
    #[serde(rename = "Item1")]
    pub item1: Option<f64>,
    #[serde(rename = "Item2")]
    pub item2: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UserDto {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "ServerName")]
    pub server_name: Option<String>,
    #[serde(rename = "ConnectUserName")]
    pub connect_user_name: Option<String>,
    #[serde(rename = "ConnectLinkType")]
    pub connect_link_type: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "PrimaryImageTag")]
    pub primary_image_tag: Option<String>,
    #[serde(rename = "HasPassword")]
    pub has_password: Option<bool>,
    #[serde(rename = "HasConfiguredPassword")]
    pub has_configured_password: Option<bool>,
    #[serde(rename = "HasConfiguredEasyPassword")]
    pub has_configured_easy_password: Option<bool>,
    #[serde(rename = "EnableAutoLogin")]
    pub enable_auto_login: Option<bool>,
    #[serde(rename = "LastLoginDate")]
    pub last_login_date: Option<String>,
    #[serde(rename = "LastActivityDate")]
    pub last_activity_date: Option<String>,
    #[serde(rename = "Configuration")]
    pub configuration: Option<ConfigurationUserConfiguration>,
    #[serde(rename = "Policy")]
    pub policy: Option<UsersUserPolicy>,
    #[serde(rename = "PrimaryImageAspectRatio")]
    pub primary_image_aspect_ratio: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationUserConfiguration {
    #[serde(rename = "AudioLanguagePreference")]
    pub audio_language_preference: Option<String>,
    #[serde(rename = "PlayDefaultAudioTrack")]
    pub play_default_audio_track: Option<bool>,
    #[serde(rename = "SubtitleLanguagePreference")]
    pub subtitle_language_preference: Option<String>,
    #[serde(rename = "DisplayMissingEpisodes")]
    pub display_missing_episodes: Option<bool>,
    #[serde(rename = "GroupedFolders")]
    pub grouped_folders: Option<Vec<String>>,
    #[serde(rename = "SubtitleMode")]
    pub subtitle_mode: Option<String>,
    #[serde(rename = "DisplayCollectionsView")]
    pub display_collections_view: Option<bool>,
    #[serde(rename = "EnableLocalPassword")]
    pub enable_local_password: Option<bool>,
    #[serde(rename = "OrderedViews")]
    pub ordered_views: Option<Vec<String>>,
    #[serde(rename = "LatestItemsExcludes")]
    pub latest_items_excludes: Option<Vec<String>>,
    #[serde(rename = "MyMediaExcludes")]
    pub my_media_excludes: Option<Vec<String>>,
    #[serde(rename = "HidePlayedInLatest")]
    pub hide_played_in_latest: Option<bool>,
    #[serde(rename = "RememberAudioSelections")]
    pub remember_audio_selections: Option<bool>,
    #[serde(rename = "RememberSubtitleSelections")]
    pub remember_subtitle_selections: Option<bool>,
    #[serde(rename = "EnableNextEpisodeAutoPlay")]
    pub enable_next_episode_auto_play: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UsersUserPolicy {
    #[serde(rename = "IsAdministrator")]
    pub is_administrator: Option<bool>,
    #[serde(rename = "IsHidden")]
    pub is_hidden: Option<bool>,
    #[serde(rename = "IsHiddenRemotely")]
    pub is_hidden_remotely: Option<bool>,
    #[serde(rename = "IsDisabled")]
    pub is_disabled: Option<bool>,
    #[serde(rename = "MaxParentalRating")]
    pub max_parental_rating: Option<i32>,
    #[serde(rename = "BlockedTags")]
    pub blocked_tags: Option<Vec<String>>,
    #[serde(rename = "EnableUserPreferenceAccess")]
    pub enable_user_preference_access: Option<bool>,
    #[serde(rename = "AccessSchedules")]
    pub access_schedules: Option<Vec<ConfigurationAccessSchedule>>,
    #[serde(rename = "BlockUnratedItems")]
    pub block_unrated_items: Option<Vec<String>>,
    #[serde(rename = "EnableRemoteControlOfOtherUsers")]
    pub enable_remote_control_of_other_users: Option<bool>,
    #[serde(rename = "EnableSharedDeviceControl")]
    pub enable_shared_device_control: Option<bool>,
    #[serde(rename = "EnableRemoteAccess")]
    pub enable_remote_access: Option<bool>,
    #[serde(rename = "EnableLiveTvManagement")]
    pub enable_live_tv_management: Option<bool>,
    #[serde(rename = "EnableLiveTvAccess")]
    pub enable_live_tv_access: Option<bool>,
    #[serde(rename = "EnableMediaPlayback")]
    pub enable_media_playback: Option<bool>,
    #[serde(rename = "EnableAudioPlaybackTranscoding")]
    pub enable_audio_playback_transcoding: Option<bool>,
    #[serde(rename = "EnableVideoPlaybackTranscoding")]
    pub enable_video_playback_transcoding: Option<bool>,
    #[serde(rename = "EnablePlaybackRemuxing")]
    pub enable_playback_remuxing: Option<bool>,
    #[serde(rename = "EnableContentDeletion")]
    pub enable_content_deletion: Option<bool>,
    #[serde(rename = "EnableContentDeletionFromFolders")]
    pub enable_content_deletion_from_folders: Option<Vec<String>>,
    #[serde(rename = "EnableContentDownloading")]
    pub enable_content_downloading: Option<bool>,
    #[serde(rename = "EnableSubtitleDownloading")]
    pub enable_subtitle_downloading: Option<bool>,
    #[serde(rename = "EnableSubtitleManagement")]
    pub enable_subtitle_management: Option<bool>,
    #[serde(rename = "EnableSyncTranscoding")]
    pub enable_sync_transcoding: Option<bool>,
    #[serde(rename = "EnableMediaConversion")]
    pub enable_media_conversion: Option<bool>,
    #[serde(rename = "EnabledDevices")]
    pub enabled_devices: Option<Vec<String>>,
    #[serde(rename = "EnableAllDevices")]
    pub enable_all_devices: Option<bool>,
    #[serde(rename = "EnabledChannels")]
    pub enabled_channels: Option<Vec<String>>,
    #[serde(rename = "EnableAllChannels")]
    pub enable_all_channels: Option<bool>,
    #[serde(rename = "EnabledFolders")]
    pub enabled_folders: Option<Vec<String>>,
    #[serde(rename = "EnableAllFolders")]
    pub enable_all_folders: Option<bool>,
    #[serde(rename = "InvalidLoginAttemptCount")]
    pub invalid_login_attempt_count: Option<i32>,
    #[serde(rename = "EnablePublicSharing")]
    pub enable_public_sharing: Option<bool>,
    #[serde(rename = "BlockedMediaFolders")]
    pub blocked_media_folders: Option<Vec<String>>,
    #[serde(rename = "BlockedChannels")]
    pub blocked_channels: Option<Vec<String>>,
    #[serde(rename = "RemoteClientBitrateLimit")]
    pub remote_client_bitrate_limit: Option<i32>,
    #[serde(rename = "AuthenticationProviderId")]
    pub authentication_provider_id: Option<String>,
    #[serde(rename = "ExcludedSubFolders")]
    pub excluded_sub_folders: Option<Vec<String>>,
    #[serde(rename = "DisablePremiumFeatures")]
    pub disable_premium_features: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationAccessSchedule {
    #[serde(rename = "DayOfWeek")]
    pub day_of_week: Option<String>,
    #[serde(rename = "StartHour")]
    pub start_hour: Option<f64>,
    #[serde(rename = "EndHour")]
    pub end_hour: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NameValuePair {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct BrandingBrandingOptions {
    #[serde(rename = "LoginDisclaimer")]
    pub login_disclaimer: Option<String>,
    #[serde(rename = "CustomCss")]
    pub custom_css: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConnectConnectAuthenticationExchangeResult {
    #[serde(rename = "LocalUserId")]
    pub local_user_id: Option<String>,
    #[serde(rename = "AccessToken")]
    pub access_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DevicesDeviceOptions {
    #[serde(rename = "CustomName")]
    pub custom_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DevicesContentUploadHistory {
    #[serde(rename = "DeviceId")]
    pub device_id: Option<String>,
    #[serde(rename = "FilesUploaded")]
    pub files_uploaded: Option<Vec<DevicesLocalFileInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DevicesLocalFileInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "MimeType")]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DisplayPreferences {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ViewType")]
    pub view_type: Option<String>,
    #[serde(rename = "SortBy")]
    pub sort_by: Option<String>,
    #[serde(rename = "IndexBy")]
    pub index_by: Option<String>,
    #[serde(rename = "RememberIndexing")]
    pub remember_indexing: Option<bool>,
    #[serde(rename = "PrimaryImageHeight")]
    pub primary_image_height: Option<i32>,
    #[serde(rename = "PrimaryImageWidth")]
    pub primary_image_width: Option<i32>,
    #[serde(rename = "CustomPrefs")]
    pub custom_prefs: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "ScrollDirection")]
    pub scroll_direction: Option<String>,
    #[serde(rename = "ShowBackdrop")]
    pub show_backdrop: Option<bool>,
    #[serde(rename = "RememberSorting")]
    pub remember_sorting: Option<bool>,
    #[serde(rename = "SortOrder")]
    pub sort_order: Option<String>,
    #[serde(rename = "ShowSidebar")]
    pub show_sidebar: Option<bool>,
    #[serde(rename = "Client")]
    pub client: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DlnaDeviceProfileInfo {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ValidatePath {
    #[serde(rename = "ValidateWriteable")]
    pub validate_writeable: Option<bool>,
    #[serde(rename = "IsFile")]
    pub is_file: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct DefaultDirectoryBrowserInfo {
    #[serde(rename = "Path")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct IoFileSystemEntryInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GameSystemSummary {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,
    #[serde(rename = "GameCount")]
    pub game_count: Option<i32>,
    #[serde(rename = "GameFileExtensions")]
    pub game_file_extensions: Option<Vec<String>>,
    #[serde(rename = "ClientInstalledGameCount")]
    pub client_installed_game_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ImageByNameInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Theme")]
    pub theme: Option<String>,
    #[serde(rename = "Context")]
    pub context: Option<String>,
    #[serde(rename = "FileLength")]
    pub file_length: Option<i64>,
    #[serde(rename = "Format")]
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryFilters {
    #[serde(rename = "Genres")]
    pub genres: Option<Vec<NameLongIdPair>>,
    #[serde(rename = "Studios")]
    pub studios: Option<Vec<NameLongIdPair>>,
    #[serde(rename = "Tags")]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryFiltersLegacy {
    #[serde(rename = "Genres")]
    pub genres: Option<Vec<String>>,
    #[serde(rename = "Tags")]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "OfficialRatings")]
    pub official_ratings: Option<Vec<String>>,
    #[serde(rename = "Years")]
    pub years: Option<Vec<i32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ItemCounts {
    #[serde(rename = "MovieCount")]
    pub movie_count: Option<i32>,
    #[serde(rename = "SeriesCount")]
    pub series_count: Option<i32>,
    #[serde(rename = "EpisodeCount")]
    pub episode_count: Option<i32>,
    #[serde(rename = "GameCount")]
    pub game_count: Option<i32>,
    #[serde(rename = "ArtistCount")]
    pub artist_count: Option<i32>,
    #[serde(rename = "ProgramCount")]
    pub program_count: Option<i32>,
    #[serde(rename = "GameSystemCount")]
    pub game_system_count: Option<i32>,
    #[serde(rename = "TrailerCount")]
    pub trailer_count: Option<i32>,
    #[serde(rename = "SongCount")]
    pub song_count: Option<i32>,
    #[serde(rename = "AlbumCount")]
    pub album_count: Option<i32>,
    #[serde(rename = "MusicVideoCount")]
    pub music_video_count: Option<i32>,
    #[serde(rename = "BoxSetCount")]
    pub box_set_count: Option<i32>,
    #[serde(rename = "BookCount")]
    pub book_count: Option<i32>,
    #[serde(rename = "ItemCount")]
    pub item_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryLibraryOptionsResult {
    #[serde(rename = "MetadataSavers")]
    pub metadata_savers: Option<Vec<LibraryLibraryOptionInfo>>,
    #[serde(rename = "MetadataReaders")]
    pub metadata_readers: Option<Vec<LibraryLibraryOptionInfo>>,
    #[serde(rename = "SubtitleFetchers")]
    pub subtitle_fetchers: Option<Vec<LibraryLibraryOptionInfo>>,
    #[serde(rename = "TypeOptions")]
    pub type_options: Option<Vec<LibraryLibraryTypeOptions>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryLibraryOptionInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "DefaultEnabled")]
    pub default_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryLibraryTypeOptions {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "MetadataFetchers")]
    pub metadata_fetchers: Option<Vec<LibraryLibraryOptionInfo>>,
    #[serde(rename = "ImageFetchers")]
    pub image_fetchers: Option<Vec<LibraryLibraryOptionInfo>>,
    #[serde(rename = "SupportedImageTypes")]
    pub supported_image_types: Option<Vec<String>>,
    #[serde(rename = "DefaultImageOptions")]
    pub default_image_options: Option<Vec<ConfigurationImageOption>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationImageOption {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[serde(rename = "MinWidth")]
    pub min_width: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryMediaFolder {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "SubFolders")]
    pub sub_folders: Option<Vec<LibrarySubFolder>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibrarySubFolder {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct VirtualFolderInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Locations")]
    pub locations: Option<Vec<String>>,
    #[serde(rename = "CollectionType")]
    pub collection_type: Option<String>,
    #[serde(rename = "LibraryOptions")]
    pub library_options: Option<ConfigurationLibraryOptions>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "PrimaryImageItemId")]
    pub primary_image_item_id: Option<String>,
    #[serde(rename = "RefreshProgress")]
    pub refresh_progress: Option<f64>,
    #[serde(rename = "RefreshStatus")]
    pub refresh_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationLibraryOptions {
    #[serde(rename = "EnableArchiveMediaFiles")]
    pub enable_archive_media_files: Option<bool>,
    #[serde(rename = "EnablePhotos")]
    pub enable_photos: Option<bool>,
    #[serde(rename = "EnableRealtimeMonitor")]
    pub enable_realtime_monitor: Option<bool>,
    #[serde(rename = "EnableChapterImageExtraction")]
    pub enable_chapter_image_extraction: Option<bool>,
    #[serde(rename = "ExtractChapterImagesDuringLibraryScan")]
    pub extract_chapter_images_during_library_scan: Option<bool>,
    #[serde(rename = "DownloadImagesInAdvance")]
    pub download_images_in_advance: Option<bool>,
    #[serde(rename = "PathInfos")]
    pub path_infos: Option<Vec<ConfigurationMediaPathInfo>>,
    #[serde(rename = "SaveLocalMetadata")]
    pub save_local_metadata: Option<bool>,
    #[serde(rename = "SaveLocalThumbnailSets")]
    pub save_local_thumbnail_sets: Option<bool>,
    #[serde(rename = "ImportMissingEpisodes")]
    pub import_missing_episodes: Option<bool>,
    #[serde(rename = "EnableAutomaticSeriesGrouping")]
    pub enable_automatic_series_grouping: Option<bool>,
    #[serde(rename = "EnableEmbeddedTitles")]
    pub enable_embedded_titles: Option<bool>,
    #[serde(rename = "EnableAudioResume")]
    pub enable_audio_resume: Option<bool>,
    #[serde(rename = "AutomaticRefreshIntervalDays")]
    pub automatic_refresh_interval_days: Option<i32>,
    #[serde(rename = "PreferredMetadataLanguage")]
    pub preferred_metadata_language: Option<String>,
    #[serde(rename = "ContentType")]
    pub content_type: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "SeasonZeroDisplayName")]
    pub season_zero_display_name: Option<String>,
    #[serde(rename = "MetadataSavers")]
    pub metadata_savers: Option<Vec<String>>,
    #[serde(rename = "DisabledLocalMetadataReaders")]
    pub disabled_local_metadata_readers: Option<Vec<String>>,
    #[serde(rename = "LocalMetadataReaderOrder")]
    pub local_metadata_reader_order: Option<Vec<String>>,
    #[serde(rename = "DisabledSubtitleFetchers")]
    pub disabled_subtitle_fetchers: Option<Vec<String>>,
    #[serde(rename = "SubtitleFetcherOrder")]
    pub subtitle_fetcher_order: Option<Vec<String>>,
    #[serde(rename = "SkipSubtitlesIfEmbeddedSubtitlesPresent")]
    pub skip_subtitles_if_embedded_subtitles_present: Option<bool>,
    #[serde(rename = "SkipSubtitlesIfAudioTrackMatches")]
    pub skip_subtitles_if_audio_track_matches: Option<bool>,
    #[serde(rename = "SubtitleDownloadLanguages")]
    pub subtitle_download_languages: Option<Vec<String>>,
    #[serde(rename = "RequirePerfectSubtitleMatch")]
    pub require_perfect_subtitle_match: Option<bool>,
    #[serde(rename = "SaveSubtitlesWithMedia")]
    pub save_subtitles_with_media: Option<bool>,
    #[serde(rename = "ForcedSubtitlesOnly")]
    pub forced_subtitles_only: Option<bool>,
    #[serde(rename = "TypeOptions")]
    pub type_options: Option<Vec<ConfigurationTypeOptions>>,
    #[serde(rename = "CollapseSingleItemFolders")]
    pub collapse_single_item_folders: Option<bool>,
    #[serde(rename = "MinResumePct")]
    pub min_resume_pct: Option<i32>,
    #[serde(rename = "MaxResumePct")]
    pub max_resume_pct: Option<i32>,
    #[serde(rename = "MinResumeDurationSeconds")]
    pub min_resume_duration_seconds: Option<i32>,
    #[serde(rename = "ThumbnailImagesIntervalSeconds")]
    pub thumbnail_images_interval_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationMediaPathInfo {
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "NetworkPath")]
    pub network_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationTypeOptions {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "MetadataFetchers")]
    pub metadata_fetchers: Option<Vec<String>>,
    #[serde(rename = "MetadataFetcherOrder")]
    pub metadata_fetcher_order: Option<Vec<String>>,
    #[serde(rename = "ImageFetchers")]
    pub image_fetchers: Option<Vec<String>>,
    #[serde(rename = "ImageFetcherOrder")]
    pub image_fetcher_order: Option<Vec<String>>,
    #[serde(rename = "ImageOptions")]
    pub image_options: Option<Vec<ConfigurationImageOption>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryAddVirtualFolder {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "CollectionType")]
    pub collection_type: Option<String>,
    #[serde(rename = "RefreshLibrary")]
    pub refresh_library: Option<bool>,
    #[serde(rename = "Paths")]
    pub paths: Option<Vec<String>>,
    #[serde(rename = "LibraryOptions")]
    pub library_options: Option<ConfigurationLibraryOptions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaInfoLiveStreamRequest {
    #[serde(rename = "OpenToken")]
    pub open_token: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: Option<String>,
    #[serde(rename = "MaxStreamingBitrate")]
    pub max_streaming_bitrate: Option<i64>,
    #[serde(rename = "StartTimeTicks")]
    pub start_time_ticks: Option<i64>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "MaxAudioChannels")]
    pub max_audio_channels: Option<i32>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "DeviceProfile")]
    pub device_profile: Option<DlnaDeviceProfile>,
    #[serde(rename = "EnableDirectPlay")]
    pub enable_direct_play: Option<bool>,
    #[serde(rename = "EnableDirectStream")]
    pub enable_direct_stream: Option<bool>,
    #[serde(rename = "EnableTranscoding")]
    pub enable_transcoding: Option<bool>,
    #[serde(rename = "AllowVideoStreamCopy")]
    pub allow_video_stream_copy: Option<bool>,
    #[serde(rename = "AllowAudioStreamCopy")]
    pub allow_audio_stream_copy: Option<bool>,
    #[serde(rename = "DirectPlayProtocols")]
    pub direct_play_protocols: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaInfoLiveStreamResponse {
    #[serde(rename = "MediaSource")]
    pub media_source: Option<MediaSourceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvSetChannelMapping {
    #[serde(rename = "TunerChannelId")]
    pub tuner_channel_id: Option<String>,
    #[serde(rename = "ProviderChannelId")]
    pub provider_channel_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvListingsProviderInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "SetupUrl")]
    pub setup_url: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Username")]
    pub username: Option<String>,
    #[serde(rename = "Password")]
    pub password: Option<String>,
    #[serde(rename = "ListingsId")]
    pub listings_id: Option<String>,
    #[serde(rename = "ZipCode")]
    pub zip_code: Option<String>,
    #[serde(rename = "Country")]
    pub country: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "EnabledTuners")]
    pub enabled_tuners: Option<Vec<String>>,
    #[serde(rename = "EnableAllTuners")]
    pub enable_all_tuners: Option<bool>,
    #[serde(rename = "NewsCategories")]
    pub news_categories: Option<Vec<String>>,
    #[serde(rename = "SportsCategories")]
    pub sports_categories: Option<Vec<String>>,
    #[serde(rename = "KidsCategories")]
    pub kids_categories: Option<Vec<String>>,
    #[serde(rename = "MovieCategories")]
    pub movie_categories: Option<Vec<String>>,
    #[serde(rename = "ChannelMappings")]
    pub channel_mappings: Option<Vec<NameValuePair>>,
    #[serde(rename = "MoviePrefix")]
    pub movie_prefix: Option<String>,
    #[serde(rename = "PreferredLanguage")]
    pub preferred_language: Option<String>,
    #[serde(rename = "UserAgent")]
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvTunerHostInfo {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Url")]
    pub url: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "DeviceId")]
    pub device_id: Option<String>,
    #[serde(rename = "FriendlyName")]
    pub friendly_name: Option<String>,
    #[serde(rename = "ImportFavoritesOnly")]
    pub import_favorites_only: Option<bool>,
    #[serde(rename = "AllowHWTranscoding")]
    pub allow_hw_transcoding: Option<bool>,
    #[serde(rename = "Source")]
    pub source: Option<String>,
    #[serde(rename = "TunerCount")]
    pub tuner_count: Option<i32>,
    #[serde(rename = "UserAgent")]
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvLiveTvInfo {
    #[serde(rename = "Services")]
    pub services: Option<Vec<LiveTvLiveTvServiceInfo>>,
    #[serde(rename = "IsEnabled")]
    pub is_enabled: Option<bool>,
    #[serde(rename = "EnabledUsers")]
    pub enabled_users: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvLiveTvServiceInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "HomePageUrl")]
    pub home_page_url: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "StatusMessage")]
    pub status_message: Option<String>,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "HasUpdateAvailable")]
    pub has_update_available: Option<bool>,
    #[serde(rename = "IsVisible")]
    pub is_visible: Option<bool>,
    #[serde(rename = "Tuners")]
    pub tuners: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvGetPrograms {
    #[serde(rename = "IsAiring")]
    pub is_airing: Option<bool>,
    #[serde(rename = "EnableTotalRecordCount")]
    pub enable_total_record_count: Option<bool>,
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: Option<String>,
    #[serde(rename = "LibrarySeriesId")]
    pub library_series_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultLiveTvTimerInfoDto {
    #[serde(rename = "Items")]
    pub items: Option<Vec<LiveTvTimerInfoDto>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvTimerInfoDto {
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: Option<String>,
    #[serde(rename = "ExternalSeriesTimerId")]
    pub external_series_timer_id: Option<String>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "ProgramInfo")]
    pub program_info: Option<BaseItemDto>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "ExternalId")]
    pub external_id: Option<String>,
    #[serde(rename = "ChannelId")]
    pub channel_id: Option<String>,
    #[serde(rename = "ExternalChannelId")]
    pub external_channel_id: Option<String>,
    #[serde(rename = "ChannelName")]
    pub channel_name: Option<String>,
    #[serde(rename = "ChannelPrimaryImageTag")]
    pub channel_primary_image_tag: Option<String>,
    #[serde(rename = "ProgramId")]
    pub program_id: Option<String>,
    #[serde(rename = "ExternalProgramId")]
    pub external_program_id: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Overview")]
    pub overview: Option<String>,
    #[serde(rename = "StartDate")]
    pub start_date: Option<String>,
    #[serde(rename = "EndDate")]
    pub end_date: Option<String>,
    #[serde(rename = "ServiceName")]
    pub service_name: Option<String>,
    #[serde(rename = "Priority")]
    pub priority: Option<i32>,
    #[serde(rename = "PrePaddingSeconds")]
    pub pre_padding_seconds: Option<i32>,
    #[serde(rename = "PostPaddingSeconds")]
    pub post_padding_seconds: Option<i32>,
    #[serde(rename = "IsPrePaddingRequired")]
    pub is_pre_padding_required: Option<bool>,
    #[serde(rename = "ParentBackdropItemId")]
    pub parent_backdrop_item_id: Option<String>,
    #[serde(rename = "ParentBackdropImageTags")]
    pub parent_backdrop_image_tags: Option<Vec<String>>,
    #[serde(rename = "IsPostPaddingRequired")]
    pub is_post_padding_required: Option<bool>,
    #[serde(rename = "KeepUntil")]
    pub keep_until: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultLiveTvSeriesTimerInfoDto {
    #[serde(rename = "Items")]
    pub items: Option<Vec<LiveTvSeriesTimerInfoDto>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvSeriesTimerInfoDto {
    #[serde(rename = "RecordAnyTime")]
    pub record_any_time: Option<bool>,
    #[serde(rename = "SkipEpisodesInLibrary")]
    pub skip_episodes_in_library: Option<bool>,
    #[serde(rename = "RecordAnyChannel")]
    pub record_any_channel: Option<bool>,
    #[serde(rename = "KeepUpTo")]
    pub keep_up_to: Option<i32>,
    #[serde(rename = "RecordNewOnly")]
    pub record_new_only: Option<bool>,
    #[serde(rename = "Days")]
    pub days: Option<Vec<String>>,
    #[serde(rename = "DayPattern")]
    pub day_pattern: Option<String>,
    #[serde(rename = "ImageTags")]
    pub image_tags: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "ParentThumbItemId")]
    pub parent_thumb_item_id: Option<String>,
    #[serde(rename = "ParentThumbImageTag")]
    pub parent_thumb_image_tag: Option<String>,
    #[serde(rename = "ParentPrimaryImageItemId")]
    pub parent_primary_image_item_id: Option<String>,
    #[serde(rename = "ParentPrimaryImageTag")]
    pub parent_primary_image_tag: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "ExternalId")]
    pub external_id: Option<String>,
    #[serde(rename = "ChannelId")]
    pub channel_id: Option<String>,
    #[serde(rename = "ExternalChannelId")]
    pub external_channel_id: Option<String>,
    #[serde(rename = "ChannelName")]
    pub channel_name: Option<String>,
    #[serde(rename = "ChannelPrimaryImageTag")]
    pub channel_primary_image_tag: Option<String>,
    #[serde(rename = "ProgramId")]
    pub program_id: Option<String>,
    #[serde(rename = "ExternalProgramId")]
    pub external_program_id: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Overview")]
    pub overview: Option<String>,
    #[serde(rename = "StartDate")]
    pub start_date: Option<String>,
    #[serde(rename = "EndDate")]
    pub end_date: Option<String>,
    #[serde(rename = "ServiceName")]
    pub service_name: Option<String>,
    #[serde(rename = "Priority")]
    pub priority: Option<i32>,
    #[serde(rename = "PrePaddingSeconds")]
    pub pre_padding_seconds: Option<i32>,
    #[serde(rename = "PostPaddingSeconds")]
    pub post_padding_seconds: Option<i32>,
    #[serde(rename = "IsPrePaddingRequired")]
    pub is_pre_padding_required: Option<bool>,
    #[serde(rename = "ParentBackdropItemId")]
    pub parent_backdrop_item_id: Option<String>,
    #[serde(rename = "ParentBackdropImageTags")]
    pub parent_backdrop_image_tags: Option<Vec<String>>,
    #[serde(rename = "IsPostPaddingRequired")]
    pub is_post_padding_required: Option<bool>,
    #[serde(rename = "KeepUntil")]
    pub keep_until: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvGuideInfo {
    #[serde(rename = "StartDate")]
    pub start_date: Option<String>,
    #[serde(rename = "EndDate")]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ParentalRating {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GlobalizationLocalizatonOption {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Value")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GlobalizationCountryInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,
    #[serde(rename = "TwoLetterISORegionName")]
    pub two_letter_iso_region_name: Option<String>,
    #[serde(rename = "ThreeLetterISORegionName")]
    pub three_letter_iso_region_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GlobalizationCultureDto {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,
    #[serde(rename = "TwoLetterISOLanguageName")]
    pub two_letter_iso_language_name: Option<String>,
    #[serde(rename = "ThreeLetterISOLanguageName")]
    pub three_letter_iso_language_name: Option<String>,
    #[serde(rename = "ThreeLetterISOLanguageNames")]
    pub three_letter_iso_language_names: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RecommendationDto {
    #[serde(rename = "Items")]
    pub items: Option<Vec<BaseItemDto>>,
    #[serde(rename = "RecommendationType")]
    pub recommendation_type: Option<String>,
    #[serde(rename = "BaselineItemName")]
    pub baseline_item_name: Option<String>,
    #[serde(rename = "CategoryId")]
    pub category_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultNewsNewsItem {
    #[serde(rename = "Items")]
    pub items: Option<Vec<NewsNewsItem>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NewsNewsItem {
    #[serde(rename = "Title")]
    pub title: Option<String>,
    #[serde(rename = "Link")]
    pub link: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "DescriptionHtml")]
    pub description_html: Option<String>,
    #[serde(rename = "Guid")]
    pub guid: Option<String>,
    #[serde(rename = "Date")]
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NotificationsNotificationTypeInfo {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Enabled")]
    pub enabled: Option<bool>,
    #[serde(rename = "Category")]
    pub category: Option<String>,
    #[serde(rename = "IsBasedOnUserEvent")]
    pub is_based_on_user_event: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyNotificationsApiNotificationResult {
    #[serde(rename = "Notifications")]
    pub notifications: Option<Vec<EmbyNotificationsApiNotification>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyNotificationsApiNotification {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "Date")]
    pub date: Option<String>,
    #[serde(rename = "IsRead")]
    pub is_read: Option<bool>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Url")]
    pub url: Option<String>,
    #[serde(rename = "Level")]
    pub level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyReportsApiModelReportResult {
    #[serde(rename = "Rows")]
    pub rows: Option<Vec<EmbyReportsApiModelReportRow>>,
    #[serde(rename = "Headers")]
    pub headers: Option<Vec<EmbyReportsApiModelReportHeader>>,
    #[serde(rename = "Groups")]
    pub groups: Option<Vec<EmbyReportsApiModelReportGroup>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
    #[serde(rename = "IsGrouped")]
    pub is_grouped: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyReportsApiModelReportRow {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "HasImageTagsBackdrop")]
    pub has_image_tags_backdrop: Option<bool>,
    #[serde(rename = "HasImageTagsPrimary")]
    pub has_image_tags_primary: Option<bool>,
    #[serde(rename = "HasImageTagsLogo")]
    pub has_image_tags_logo: Option<bool>,
    #[serde(rename = "HasLocalTrailer")]
    pub has_local_trailer: Option<bool>,
    #[serde(rename = "HasLockData")]
    pub has_lock_data: Option<bool>,
    #[serde(rename = "HasEmbeddedImage")]
    pub has_embedded_image: Option<bool>,
    #[serde(rename = "HasSubtitles")]
    pub has_subtitles: Option<bool>,
    #[serde(rename = "HasSpecials")]
    pub has_specials: Option<bool>,
    #[serde(rename = "Columns")]
    pub columns: Option<Vec<EmbyReportsApiModelReportItem>>,
    #[serde(rename = "RowType")]
    pub row_type: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyReportsApiModelReportItem {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Image")]
    pub image: Option<String>,
    #[serde(rename = "CustomTag")]
    pub custom_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyReportsApiModelReportHeader {
    #[serde(rename = "HeaderFieldType")]
    pub header_field_type: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "FieldName")]
    pub field_name: Option<String>,
    #[serde(rename = "SortField")]
    pub sort_field: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "ItemViewType")]
    pub item_view_type: Option<String>,
    #[serde(rename = "Visible")]
    pub visible: Option<bool>,
    #[serde(rename = "DisplayType")]
    pub display_type: Option<String>,
    #[serde(rename = "ShowHeaderLabel")]
    pub show_header_label: Option<bool>,
    #[serde(rename = "CanGroup")]
    pub can_group: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyReportsApiModelReportGroup {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Rows")]
    pub rows: Option<Vec<EmbyReportsApiModelReportRow>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SearchSearchHintResult {
    #[serde(rename = "SearchHints")]
    pub search_hints: Option<Vec<SearchSearchHint>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SearchSearchHint {
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "Id")]
    pub id: Option<i64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MatchedTerm")]
    pub matched_term: Option<String>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ProductionYear")]
    pub production_year: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PrimaryImageTag")]
    pub primary_image_tag: Option<String>,
    #[serde(rename = "ThumbImageTag")]
    pub thumb_image_tag: Option<String>,
    #[serde(rename = "ThumbImageItemId")]
    pub thumb_image_item_id: Option<String>,
    #[serde(rename = "BackdropImageTag")]
    pub backdrop_image_tag: Option<String>,
    #[serde(rename = "BackdropImageItemId")]
    pub backdrop_image_item_id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "IsFolder")]
    pub is_folder: Option<bool>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "MediaType")]
    pub media_type: Option<String>,
    #[serde(rename = "StartDate")]
    pub start_date: Option<String>,
    #[serde(rename = "EndDate")]
    pub end_date: Option<String>,
    #[serde(rename = "Series")]
    pub series: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "AlbumId")]
    pub album_id: Option<i64>,
    #[serde(rename = "AlbumArtist")]
    pub album_artist: Option<String>,
    #[serde(rename = "Artists")]
    pub artists: Option<Vec<String>>,
    #[serde(rename = "SongCount")]
    pub song_count: Option<i32>,
    #[serde(rename = "EpisodeCount")]
    pub episode_count: Option<i32>,
    #[serde(rename = "ChannelName")]
    pub channel_name: Option<String>,
    #[serde(rename = "PrimaryImageAspectRatio")]
    pub primary_image_aspect_ratio: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaybackStartInfo {
    #[serde(rename = "CanSeek")]
    pub can_seek: Option<bool>,
    #[serde(rename = "Item")]
    pub item: Option<BaseItemDto>,
    #[serde(rename = "NowPlayingQueue")]
    pub now_playing_queue: Option<Vec<QueueItem>>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "SessionId")]
    pub session_id: Option<String>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "IsPaused")]
    pub is_paused: Option<bool>,
    #[serde(rename = "IsMuted")]
    pub is_muted: Option<bool>,
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "PlaybackStartTimeTicks")]
    pub playback_start_time_ticks: Option<i64>,
    #[serde(rename = "VolumeLevel")]
    pub volume_level: Option<i32>,
    #[serde(rename = "Brightness")]
    pub brightness: Option<i32>,
    #[serde(rename = "AspectRatio")]
    pub aspect_ratio: Option<String>,
    #[serde(rename = "PlayMethod")]
    pub play_method: Option<String>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: Option<String>,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: Option<String>,
    #[serde(rename = "RepeatMode")]
    pub repeat_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueueItem {
    #[serde(rename = "Id")]
    pub id: Option<i64>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncSyncTarget {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultSyncSyncJob {
    #[serde(rename = "Items")]
    pub items: Option<Vec<SyncSyncJob>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncSyncJob {
    #[serde(rename = "Id")]
    pub id: Option<i64>,
    #[serde(rename = "TargetId")]
    pub target_id: Option<String>,
    #[serde(rename = "TargetName")]
    pub target_name: Option<String>,
    #[serde(rename = "Quality")]
    pub quality: Option<String>,
    #[serde(rename = "Bitrate")]
    pub bitrate: Option<i32>,
    #[serde(rename = "Profile")]
    pub profile: Option<String>,
    #[serde(rename = "Category")]
    pub category: Option<String>,
    #[serde(rename = "ParentId")]
    pub parent_id: Option<i64>,
    #[serde(rename = "Progress")]
    pub progress: Option<f64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<i64>,
    #[serde(rename = "UnwatchedOnly")]
    pub unwatched_only: Option<bool>,
    #[serde(rename = "SyncNewContent")]
    pub sync_new_content: Option<bool>,
    #[serde(rename = "ItemLimit")]
    pub item_limit: Option<i32>,
    #[serde(rename = "RequestedItemIds")]
    pub requested_item_ids: Option<Vec<i64>>,
    #[serde(rename = "DateCreated")]
    pub date_created: Option<String>,
    #[serde(rename = "DateLastModified")]
    pub date_last_modified: Option<String>,
    #[serde(rename = "ItemCount")]
    pub item_count: Option<i32>,
    #[serde(rename = "ParentName")]
    pub parent_name: Option<String>,
    #[serde(rename = "PrimaryImageItemId")]
    pub primary_image_item_id: Option<String>,
    #[serde(rename = "PrimaryImageTag")]
    pub primary_image_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultSyncModelSyncJobItem {
    #[serde(rename = "Items")]
    pub items: Option<Vec<SyncModelSyncJobItem>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncJobItem {
    #[serde(rename = "Id")]
    pub id: Option<i64>,
    #[serde(rename = "JobId")]
    pub job_id: Option<i64>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "ItemName")]
    pub item_name: Option<String>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "MediaSource")]
    pub media_source: Option<MediaSourceInfo>,
    #[serde(rename = "TargetId")]
    pub target_id: Option<String>,
    #[serde(rename = "OutputPath")]
    pub output_path: Option<String>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
    #[serde(rename = "Progress")]
    pub progress: Option<f64>,
    #[serde(rename = "DateCreated")]
    pub date_created: Option<String>,
    #[serde(rename = "PrimaryImageItemId")]
    pub primary_image_item_id: Option<i64>,
    #[serde(rename = "PrimaryImageTag")]
    pub primary_image_tag: Option<String>,
    #[serde(rename = "TemporaryPath")]
    pub temporary_path: Option<String>,
    #[serde(rename = "AdditionalFiles")]
    pub additional_files: Option<Vec<SyncModelItemFileInfo>>,
    #[serde(rename = "ItemDateModifiedTicks")]
    pub item_date_modified_ticks: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelItemFileInfo {
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "ImageType")]
    pub image_type: Option<String>,
    #[serde(rename = "Index")]
    pub index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncJobRequest {
    #[serde(rename = "TargetId")]
    pub target_id: Option<String>,
    #[serde(rename = "ItemIds")]
    pub item_ids: Option<Vec<String>>,
    #[serde(rename = "Category")]
    pub category: Option<String>,
    #[serde(rename = "ParentId")]
    pub parent_id: Option<String>,
    #[serde(rename = "Quality")]
    pub quality: Option<String>,
    #[serde(rename = "Profile")]
    pub profile: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "UnwatchedOnly")]
    pub unwatched_only: Option<bool>,
    #[serde(rename = "SyncNewContent")]
    pub sync_new_content: Option<bool>,
    #[serde(rename = "ItemLimit")]
    pub item_limit: Option<i32>,
    #[serde(rename = "Bitrate")]
    pub bitrate: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncJobCreationResult {
    #[serde(rename = "Job")]
    pub job: Option<SyncSyncJob>,
    #[serde(rename = "JobItems")]
    pub job_items: Option<Vec<SyncModelSyncJobItem>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncDialogOptions {
    #[serde(rename = "Targets")]
    pub targets: Option<Vec<SyncSyncTarget>>,
    #[serde(rename = "Options")]
    pub options: Option<Vec<String>>,
    #[serde(rename = "QualityOptions")]
    pub quality_options: Option<Vec<SyncModelSyncQualityOption>>,
    #[serde(rename = "ProfileOptions")]
    pub profile_options: Option<Vec<SyncModelSyncProfileOption>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncQualityOption {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "IsDefault")]
    pub is_default: Option<bool>,
    #[serde(rename = "IsOriginalQuality")]
    pub is_original_quality: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncProfileOption {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "IsDefault")]
    pub is_default: Option<bool>,
    #[serde(rename = "EnableQualityOptions")]
    pub enable_quality_options: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UsersUserAction {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "Date")]
    pub date: Option<String>,
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncDataRequest {
    #[serde(rename = "LocalItemIds")]
    pub local_item_ids: Option<Vec<String>>,
    #[serde(rename = "TargetId")]
    pub target_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncDataResponse {
    #[serde(rename = "ItemIdsToRemove")]
    pub item_ids_to_remove: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationServerConfiguration {
    #[serde(rename = "EnableUPnP")]
    pub enable_u_pn_p: Option<bool>,
    #[serde(rename = "PublicPort")]
    pub public_port: Option<i32>,
    #[serde(rename = "PublicHttpsPort")]
    pub public_https_port: Option<i32>,
    #[serde(rename = "HttpServerPortNumber")]
    pub http_server_port_number: Option<i32>,
    #[serde(rename = "HttpsPortNumber")]
    pub https_port_number: Option<i32>,
    #[serde(rename = "EnableHttps")]
    pub enable_https: Option<bool>,
    #[serde(rename = "SubtitlePermissionsUpgraded")]
    pub subtitle_permissions_upgraded: Option<bool>,
    #[serde(rename = "CertificatePath")]
    pub certificate_path: Option<String>,
    #[serde(rename = "CertificatePassword")]
    pub certificate_password: Option<String>,
    #[serde(rename = "IsPortAuthorized")]
    pub is_port_authorized: Option<bool>,
    #[serde(rename = "AutoRunWebApp")]
    pub auto_run_web_app: Option<bool>,
    #[serde(rename = "EnableRemoteAccess")]
    pub enable_remote_access: Option<bool>,
    #[serde(rename = "LogAllQueryTimes")]
    pub log_all_query_times: Option<bool>,
    #[serde(rename = "EnableCaseSensitiveItemIds")]
    pub enable_case_sensitive_item_ids: Option<bool>,
    #[serde(rename = "MetadataPath")]
    pub metadata_path: Option<String>,
    #[serde(rename = "MetadataNetworkPath")]
    pub metadata_network_path: Option<String>,
    #[serde(rename = "PreferredMetadataLanguage")]
    pub preferred_metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "SortReplaceCharacters")]
    pub sort_replace_characters: Option<Vec<String>>,
    #[serde(rename = "SortRemoveCharacters")]
    pub sort_remove_characters: Option<Vec<String>>,
    #[serde(rename = "SortRemoveWords")]
    pub sort_remove_words: Option<Vec<String>>,
    #[serde(rename = "LibraryMonitorDelay")]
    pub library_monitor_delay: Option<i32>,
    #[serde(rename = "EnableDashboardResponseCaching")]
    pub enable_dashboard_response_caching: Option<bool>,
    #[serde(rename = "DashboardSourcePath")]
    pub dashboard_source_path: Option<String>,
    #[serde(rename = "ImageSavingConvention")]
    pub image_saving_convention: Option<String>,
    #[serde(rename = "EnableAutomaticRestart")]
    pub enable_automatic_restart: Option<bool>,
    #[serde(rename = "SkipDeserializationForBasicTypes")]
    pub skip_deserialization_for_basic_types: Option<bool>,
    #[serde(rename = "ServerName")]
    pub server_name: Option<String>,
    #[serde(rename = "WanDdns")]
    pub wan_ddns: Option<String>,
    #[serde(rename = "UICulture")]
    pub ui_culture: Option<String>,
    #[serde(rename = "SaveMetadataHidden")]
    pub save_metadata_hidden: Option<bool>,
    #[serde(rename = "RemoteClientBitrateLimit")]
    pub remote_client_bitrate_limit: Option<i32>,
    #[serde(rename = "SchemaVersion")]
    pub schema_version: Option<i32>,
    #[serde(rename = "DisplaySpecialsWithinSeasons")]
    pub display_specials_within_seasons: Option<bool>,
    #[serde(rename = "LocalNetworkSubnets")]
    pub local_network_subnets: Option<Vec<String>>,
    #[serde(rename = "LocalNetworkAddresses")]
    pub local_network_addresses: Option<Vec<String>>,
    #[serde(rename = "EnableExternalContentInSuggestions")]
    pub enable_external_content_in_suggestions: Option<bool>,
    #[serde(rename = "RequireHttps")]
    pub require_https: Option<bool>,
    #[serde(rename = "IsBehindProxy")]
    pub is_behind_proxy: Option<bool>,
    #[serde(rename = "RemoteIPFilter")]
    pub remote_ip_filter: Option<Vec<String>>,
    #[serde(rename = "IsRemoteIPFilterBlacklist")]
    pub is_remote_ip_filter_blacklist: Option<bool>,
    #[serde(rename = "ImageExtractionTimeoutMs")]
    pub image_extraction_timeout_ms: Option<i32>,
    #[serde(rename = "PathSubstitutions")]
    pub path_substitutions: Option<Vec<ConfigurationPathSubstitution>>,
    #[serde(rename = "UninstalledPlugins")]
    pub uninstalled_plugins: Option<Vec<String>>,
    #[serde(rename = "CollapseVideoFolders")]
    pub collapse_video_folders: Option<bool>,
    #[serde(rename = "EnableOriginalTrackTitles")]
    pub enable_original_track_titles: Option<bool>,
    #[serde(rename = "EnableDebugLevelLogging")]
    pub enable_debug_level_logging: Option<bool>,
    #[serde(rename = "EnableAutoUpdate")]
    pub enable_auto_update: Option<bool>,
    #[serde(rename = "LogFileRetentionDays")]
    pub log_file_retention_days: Option<i32>,
    #[serde(rename = "RunAtStartup")]
    pub run_at_startup: Option<bool>,
    #[serde(rename = "IsStartupWizardCompleted")]
    pub is_startup_wizard_completed: Option<bool>,
    #[serde(rename = "CachePath")]
    pub cache_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationPathSubstitution {
    #[serde(rename = "From")]
    pub from: Option<String>,
    #[serde(rename = "To")]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct WakeOnLanInfo {
    #[serde(rename = "MacAddress")]
    pub mac_address: Option<String>,
    #[serde(rename = "BroadcastAddress")]
    pub broadcast_address: Option<String>,
    #[serde(rename = "Port")]
    pub port: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LogFile {
    #[serde(rename = "DateCreated")]
    pub date_created: Option<String>,
    #[serde(rename = "DateModified")]
    pub date_modified: Option<String>,
    #[serde(rename = "Size")]
    pub size: Option<i64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SystemInfo {
    #[serde(rename = "SystemUpdateLevel")]
    pub system_update_level: Option<String>,
    #[serde(rename = "OperatingSystemDisplayName")]
    pub operating_system_display_name: Option<String>,
    #[serde(rename = "PackageName")]
    pub package_name: Option<String>,
    #[serde(rename = "HasPendingRestart")]
    pub has_pending_restart: Option<bool>,
    #[serde(rename = "IsShuttingDown")]
    pub is_shutting_down: Option<bool>,
    #[serde(rename = "SupportsLibraryMonitor")]
    pub supports_library_monitor: Option<bool>,
    #[serde(rename = "WebSocketPortNumber")]
    pub web_socket_port_number: Option<i32>,
    #[serde(rename = "CompletedInstallations")]
    pub completed_installations: Option<Vec<UpdatesInstallationInfo>>,
    #[serde(rename = "CanSelfRestart")]
    pub can_self_restart: Option<bool>,
    #[serde(rename = "CanSelfUpdate")]
    pub can_self_update: Option<bool>,
    #[serde(rename = "CanLaunchWebBrowser")]
    pub can_launch_web_browser: Option<bool>,
    #[serde(rename = "ProgramDataPath")]
    pub program_data_path: Option<String>,
    #[serde(rename = "ItemsByNamePath")]
    pub items_by_name_path: Option<String>,
    #[serde(rename = "CachePath")]
    pub cache_path: Option<String>,
    #[serde(rename = "LogPath")]
    pub log_path: Option<String>,
    #[serde(rename = "InternalMetadataPath")]
    pub internal_metadata_path: Option<String>,
    #[serde(rename = "TranscodingTempPath")]
    pub transcoding_temp_path: Option<String>,
    #[serde(rename = "HttpServerPortNumber")]
    pub http_server_port_number: Option<i32>,
    #[serde(rename = "SupportsHttps")]
    pub supports_https: Option<bool>,
    #[serde(rename = "HttpsPortNumber")]
    pub https_port_number: Option<i32>,
    #[serde(rename = "HasUpdateAvailable")]
    pub has_update_available: Option<bool>,
    #[serde(rename = "SupportsAutoRunAtStartup")]
    pub supports_auto_run_at_startup: Option<bool>,
    #[serde(rename = "HardwareAccelerationRequiresPremiere")]
    pub hardware_acceleration_requires_premiere: Option<bool>,
    #[serde(rename = "LocalAddress")]
    pub local_address: Option<String>,
    #[serde(rename = "WanAddress")]
    pub wan_address: Option<String>,
    #[serde(rename = "ServerName")]
    pub server_name: Option<String>,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "OperatingSystem")]
    pub operating_system: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UpdatesInstallationInfo {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "AssemblyGuid")]
    pub assembly_guid: Option<String>,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "UpdateClass")]
    pub update_class: Option<String>,
    #[serde(rename = "PercentComplete")]
    pub percent_complete: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct NetEndPointInfo {
    #[serde(rename = "IsLocal")]
    pub is_local: Option<bool>,
    #[serde(rename = "IsInNetwork")]
    pub is_in_network: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct AuthenticateUserByName {
    #[serde(rename = "Username")]
    pub username: Option<String>,
    #[serde(rename = "Password")]
    pub password: Option<String>,
    #[serde(rename = "Pw")]
    pub pw: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct AuthenticationAuthenticationResult {
    #[serde(rename = "User")]
    pub user: Option<UserDto>,
    #[serde(rename = "SessionInfo")]
    pub session_info: Option<SessionSessionInfo>,
    #[serde(rename = "AccessToken")]
    pub access_token: Option<String>,
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct CreateUserByName {
    #[serde(rename = "Name")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ForgotPassword {
    #[serde(rename = "EnteredUsername")]
    pub entered_username: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UsersForgotPasswordResult {
    #[serde(rename = "Action")]
    pub action: Option<String>,
    #[serde(rename = "PinFile")]
    pub pin_file: Option<String>,
    #[serde(rename = "PinExpirationDate")]
    pub pin_expiration_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaybackReportingApiCustomQuery {
    #[serde(rename = "CustomQueryString")]
    pub custom_query_string: Option<String>,
    #[serde(rename = "ReplaceUserId")]
    pub replace_user_id: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct WebDashboardApiConfigurationPageInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "EnableInMainMenu")]
    pub enable_in_main_menu: Option<bool>,
    #[serde(rename = "MenuSection")]
    pub menu_section: Option<String>,
    #[serde(rename = "MenuIcon")]
    pub menu_icon: Option<String>,
    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,
    #[serde(rename = "ConfigurationPageType")]
    pub configuration_page_type: Option<String>,
    #[serde(rename = "PluginId")]
    pub plugin_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsVideoCodecsVideoCodecBase {
    #[serde(rename = "CodecKind")]
    pub codec_kind: Option<String>,
    #[serde(rename = "MediaTypeName")]
    pub media_type_name: Option<String>,
    #[serde(rename = "VideoMediaType")]
    pub video_media_type: Option<String>,
    #[serde(rename = "MinWidth")]
    pub min_width: Option<i32>,
    #[serde(rename = "MaxWidth")]
    pub max_width: Option<i32>,
    #[serde(rename = "MinHeight")]
    pub min_height: Option<i32>,
    #[serde(rename = "MaxHeight")]
    pub max_height: Option<i32>,
    #[serde(rename = "WidthAlignment")]
    pub width_alignment: Option<i32>,
    #[serde(rename = "HeightAlignment")]
    pub height_alignment: Option<i32>,
    #[serde(rename = "MinFrameRate")]
    pub min_frame_rate: Option<i32>,
    #[serde(rename = "MaxFrameRate")]
    pub max_frame_rate: Option<i32>,
    #[serde(rename = "SupportedColorFormats")]
    pub supported_color_formats: Option<Vec<String>>,
    #[serde(rename = "SupportedColorFormatStrings")]
    pub supported_color_format_strings: Option<Vec<String>>,
    #[serde(rename = "ProfileAndLevelInformation")]
    pub profile_and_level_information:
        Option<Vec<MediaEncodingCodecsCommonTypesProfileLevelInformation>>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "Direction")]
    pub direction: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "FrameworkCodec")]
    pub framework_codec: Option<String>,
    #[serde(rename = "IsHardwareCodec")]
    pub is_hardware_codec: Option<bool>,
    #[serde(rename = "SecondaryFramework")]
    pub secondary_framework: Option<String>,
    #[serde(rename = "SecondaryFrameworkCodec")]
    pub secondary_framework_codec: Option<String>,
    #[serde(rename = "MaxInstanceCount")]
    pub max_instance_count: Option<i32>,
    #[serde(rename = "MinBitRate")]
    pub min_bit_rate: Option<MediaEncodingCodecsCommonTypesBitRate>,
    #[serde(rename = "MaxBitRate")]
    pub max_bit_rate: Option<MediaEncodingCodecsCommonTypesBitRate>,
    #[serde(rename = "IsEnabledByDefault")]
    pub is_enabled_by_default: Option<bool>,
    #[serde(rename = "DefaultPriority")]
    pub default_priority: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesProfileLevelInformation {
    #[serde(rename = "Profile")]
    pub profile: Option<MediaEncodingCodecsCommonTypesProfileInformation>,
    #[serde(rename = "Level")]
    pub level: Option<MediaEncodingCodecsCommonTypesLevelInformation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesProfileInformation {
    #[serde(rename = "ShortName")]
    pub short_name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Details")]
    pub details: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesLevelInformation {
    #[serde(rename = "ShortName")]
    pub short_name: Option<String>,
    #[serde(rename = "Description")]
    pub description: Option<String>,
    #[serde(rename = "Ordinal")]
    pub ordinal: Option<i32>,
    #[serde(rename = "MaxBitRate")]
    pub max_bit_rate: Option<MediaEncodingCodecsCommonTypesBitRate>,
    #[serde(rename = "MaxBitRateDisplay")]
    pub max_bit_rate_display: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ResolutionRates")]
    pub resolution_rates: Option<Vec<MediaEncodingCodecsCommonTypesResolutionWithRate>>,
    #[serde(rename = "ResolutionRateStrings")]
    pub resolution_rate_strings: Option<Vec<String>>,
    #[serde(rename = "ResolutionRatesDisplay")]
    pub resolution_rates_display: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesBitRate {
    pub bps: Option<i64>,
    pub kbps: Option<f64>,
    #[serde(rename = "Mbps")]
    pub mbps: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesResolutionWithRate {
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "FrameRate")]
    pub frame_rate: Option<f64>,
    #[serde(rename = "Resolution")]
    pub resolution: Option<MediaEncodingCodecsCommonTypesResolution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaEncodingCodecsCommonTypesResolution {
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConfigurationCodecConfiguration {
    #[serde(rename = "IsEnabled")]
    pub is_enabled: Option<bool>,
    #[serde(rename = "Priority")]
    pub priority: Option<i32>,
    #[serde(rename = "CodecId")]
    pub codec_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ExternalIdInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Key")]
    pub key: Option<String>,
    #[serde(rename = "UrlFormatString")]
    pub url_format_string: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersTrailerInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersTrailerInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersTrailerInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RemoteSearchResult {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "ProductionYear")]
    pub production_year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "IndexNumberEnd")]
    pub index_number_end: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "ImageUrl")]
    pub image_url: Option<String>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "GameSystem")]
    pub game_system: Option<String>,
    #[serde(rename = "Overview")]
    pub overview: Option<String>,
    #[serde(rename = "AlbumArtist")]
    pub album_artist: Option<Box<RemoteSearchResult>>,
    #[serde(rename = "Artists")]
    pub artists: Option<Vec<RemoteSearchResult>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersBookInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersBookInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersBookInfo {
    #[serde(rename = "SeriesName")]
    pub series_name: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersMovieInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersMovieInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersMovieInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersSeriesInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersSeriesInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersSeriesInfo {
    #[serde(rename = "EpisodeAirDate")]
    pub episode_air_date: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersGameInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersGameInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersGameInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersBoxSetInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersBoxSetInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersBoxSetInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersMusicVideoInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersMusicVideoInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersMusicVideoInfo {
    #[serde(rename = "Artists")]
    pub artists: Option<Vec<String>>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersPersonLookupInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersPersonLookupInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersPersonLookupInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersAlbumInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersAlbumInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersAlbumInfo {
    #[serde(rename = "AlbumArtists")]
    pub album_artists: Option<Vec<String>>,
    #[serde(rename = "SongInfos")]
    pub song_infos: Option<Vec<ProvidersSongInfo>>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersSongInfo {
    #[serde(rename = "AlbumArtists")]
    pub album_artists: Option<Vec<String>>,
    #[serde(rename = "Album")]
    pub album: Option<String>,
    #[serde(rename = "Artists")]
    pub artists: Option<Vec<String>>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersRemoteSearchQueryProvidersArtistInfo {
    #[serde(rename = "SearchInfo")]
    pub search_info: Option<ProvidersArtistInfo>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<i64>,
    #[serde(rename = "SearchProviderName")]
    pub search_provider_name: Option<String>,
    #[serde(rename = "IncludeDisabledProviders")]
    pub include_disabled_providers: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ProvidersArtistInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "MetadataLanguage")]
    pub metadata_language: Option<String>,
    #[serde(rename = "MetadataCountryCode")]
    pub metadata_country_code: Option<String>,
    #[serde(rename = "ProviderIds")]
    pub provider_ids: Option<HashMap<String, serde_json::Value>>,
    #[serde(rename = "Year")]
    pub year: Option<i32>,
    #[serde(rename = "IndexNumber")]
    pub index_number: Option<i32>,
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[serde(rename = "PremiereDate")]
    pub premiere_date: Option<String>,
    #[serde(rename = "IsAutomated")]
    pub is_automated: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MetadataEditorInfo {
    #[serde(rename = "ParentalRatingOptions")]
    pub parental_rating_options: Option<Vec<ParentalRating>>,
    #[serde(rename = "Countries")]
    pub countries: Option<Vec<GlobalizationCountryInfo>>,
    #[serde(rename = "Cultures")]
    pub cultures: Option<Vec<GlobalizationCultureDto>>,
    #[serde(rename = "ExternalIdInfos")]
    pub external_id_infos: Option<Vec<ExternalIdInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryDeleteInfo {
    #[serde(rename = "Paths")]
    pub paths: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct AllThemeMediaResult {
    #[serde(rename = "ThemeVideosResult")]
    pub theme_videos_result: Option<ThemeMediaResult>,
    #[serde(rename = "ThemeSongsResult")]
    pub theme_songs_result: Option<ThemeMediaResult>,
    #[serde(rename = "SoundtrackSongsResult")]
    pub soundtrack_songs_result: Option<ThemeMediaResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ThemeMediaResult {
    #[serde(rename = "OwnerId")]
    pub owner_id: Option<i64>,
    #[serde(rename = "Items")]
    pub items: Option<Vec<BaseItemDto>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ImageInfo {
    #[serde(rename = "ImageType")]
    pub image_type: Option<String>,
    #[serde(rename = "ImageIndex")]
    pub image_index: Option<i32>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "Size")]
    pub size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RemoteImageResult {
    #[serde(rename = "Images")]
    pub images: Option<Vec<RemoteImageInfo>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
    #[serde(rename = "Providers")]
    pub providers: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RemoteImageInfo {
    #[serde(rename = "ProviderName")]
    pub provider_name: Option<String>,
    #[serde(rename = "Url")]
    pub url: Option<String>,
    #[serde(rename = "ThumbnailUrl")]
    pub thumbnail_url: Option<String>,
    #[serde(rename = "Height")]
    pub height: Option<i32>,
    #[serde(rename = "Width")]
    pub width: Option<i32>,
    #[serde(rename = "CommunityRating")]
    pub community_rating: Option<f64>,
    #[serde(rename = "VoteCount")]
    pub vote_count: Option<i32>,
    #[serde(rename = "Language")]
    pub language: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "RatingType")]
    pub rating_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RokuMetadataApiThumbnailSetInfo {
    #[serde(rename = "AspectRatio")]
    pub aspect_ratio: Option<f64>,
    #[serde(rename = "Thumbnails")]
    pub thumbnails: Option<Vec<RokuMetadataApiThumbnailInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RokuMetadataApiThumbnailInfo {
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "ImageTag")]
    pub image_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaInfoPlaybackInfoResponse {
    #[serde(rename = "MediaSources")]
    pub media_sources: Option<Vec<MediaSourceInfo>>,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: Option<String>,
    #[serde(rename = "ErrorCode")]
    pub error_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct MediaInfoPlaybackInfoRequest {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "MaxStreamingBitrate")]
    pub max_streaming_bitrate: Option<i64>,
    #[serde(rename = "StartTimeTicks")]
    pub start_time_ticks: Option<i64>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "MaxAudioChannels")]
    pub max_audio_channels: Option<i32>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: Option<String>,
    #[serde(rename = "DeviceProfile")]
    pub device_profile: Option<DlnaDeviceProfile>,
    #[serde(rename = "EnableDirectPlay")]
    pub enable_direct_play: Option<bool>,
    #[serde(rename = "EnableDirectStream")]
    pub enable_direct_stream: Option<bool>,
    #[serde(rename = "EnableTranscoding")]
    pub enable_transcoding: Option<bool>,
    #[serde(rename = "AllowVideoStreamCopy")]
    pub allow_video_stream_copy: Option<bool>,
    #[serde(rename = "AllowAudioStreamCopy")]
    pub allow_audio_stream_copy: Option<bool>,
    #[serde(rename = "IsPlayback")]
    pub is_playback: Option<bool>,
    #[serde(rename = "AutoOpenLiveStream")]
    pub auto_open_live_stream: Option<bool>,
    #[serde(rename = "DirectPlayProtocols")]
    pub direct_play_protocols: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryPostUpdatedMedia {
    #[serde(rename = "Updates")]
    pub updates: Option<Vec<LibraryMediaUpdateInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryMediaUpdateInfo {
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "UpdateType")]
    pub update_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryUpdateLibraryOptions {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "LibraryOptions")]
    pub library_options: Option<ConfigurationLibraryOptions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryRenameVirtualFolder {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "NewName")]
    pub new_name: Option<String>,
    #[serde(rename = "RefreshLibrary")]
    pub refresh_library: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryAddMediaPath {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "PathInfo")]
    pub path_info: Option<ConfigurationMediaPathInfo>,
    #[serde(rename = "RefreshLibrary")]
    pub refresh_library: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LiveTvListingProviderTypeInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "SetupUrl")]
    pub setup_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct EmbyNotificationsApiNotificationsSummary {
    #[serde(rename = "UnreadCount")]
    pub unread_count: Option<i32>,
    #[serde(rename = "MaxUnreadNotificationLevel")]
    pub max_unread_notification_level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlayRequest {
    #[serde(rename = "ControllingUserId")]
    pub controlling_user_id: Option<String>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GeneralCommand {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "ControllingUserId")]
    pub controlling_user_id: Option<String>,
    #[serde(rename = "Arguments")]
    pub arguments: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaybackProgressInfo {
    #[serde(rename = "CanSeek")]
    pub can_seek: Option<bool>,
    #[serde(rename = "Item")]
    pub item: Option<BaseItemDto>,
    #[serde(rename = "NowPlayingQueue")]
    pub now_playing_queue: Option<Vec<QueueItem>>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "SessionId")]
    pub session_id: Option<String>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "AudioStreamIndex")]
    pub audio_stream_index: Option<i32>,
    #[serde(rename = "SubtitleStreamIndex")]
    pub subtitle_stream_index: Option<i32>,
    #[serde(rename = "IsPaused")]
    pub is_paused: Option<bool>,
    #[serde(rename = "IsMuted")]
    pub is_muted: Option<bool>,
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "RunTimeTicks")]
    pub run_time_ticks: Option<i64>,
    #[serde(rename = "PlaybackStartTimeTicks")]
    pub playback_start_time_ticks: Option<i64>,
    #[serde(rename = "VolumeLevel")]
    pub volume_level: Option<i32>,
    #[serde(rename = "Brightness")]
    pub brightness: Option<i32>,
    #[serde(rename = "AspectRatio")]
    pub aspect_ratio: Option<String>,
    #[serde(rename = "PlayMethod")]
    pub play_method: Option<String>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: Option<String>,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: Option<String>,
    #[serde(rename = "RepeatMode")]
    pub repeat_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaybackStopInfo {
    #[serde(rename = "NowPlayingQueue")]
    pub now_playing_queue: Option<Vec<QueueItem>>,
    #[serde(rename = "PlaylistItemId")]
    pub playlist_item_id: Option<String>,
    #[serde(rename = "Item")]
    pub item: Option<BaseItemDto>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "SessionId")]
    pub session_id: Option<String>,
    #[serde(rename = "MediaSourceId")]
    pub media_source_id: Option<String>,
    #[serde(rename = "PositionTicks")]
    pub position_ticks: Option<i64>,
    #[serde(rename = "LiveStreamId")]
    pub live_stream_id: Option<String>,
    #[serde(rename = "PlaySessionId")]
    pub play_session_id: Option<String>,
    #[serde(rename = "Failed")]
    pub failed: Option<bool>,
    #[serde(rename = "NextMediaType")]
    pub next_media_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncedItemProgress {
    #[serde(rename = "Progress")]
    pub progress: Option<f64>,
    #[serde(rename = "Status")]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct SyncModelSyncedItem {
    #[serde(rename = "ServerId")]
    pub server_id: Option<String>,
    #[serde(rename = "SyncJobId")]
    pub sync_job_id: Option<i64>,
    #[serde(rename = "SyncJobName")]
    pub sync_job_name: Option<String>,
    #[serde(rename = "SyncJobDateCreated")]
    pub sync_job_date_created: Option<String>,
    #[serde(rename = "SyncJobItemId")]
    pub sync_job_item_id: Option<i64>,
    #[serde(rename = "OriginalFileName")]
    pub original_file_name: Option<String>,
    #[serde(rename = "Item")]
    pub item: Option<BaseItemDto>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "AdditionalFiles")]
    pub additional_files: Option<Vec<SyncModelItemFileInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct QueryResultActivityLogEntry {
    #[serde(rename = "Items")]
    pub items: Option<Vec<ActivityLogEntry>>,
    #[serde(rename = "TotalRecordCount")]
    pub total_record_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ActivityLogEntry {
    #[serde(rename = "Id")]
    pub id: Option<i64>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Overview")]
    pub overview: Option<String>,
    #[serde(rename = "ShortOverview")]
    pub short_overview: Option<String>,
    #[serde(rename = "Type")]
    pub r#type: Option<String>,
    #[serde(rename = "ItemId")]
    pub item_id: Option<String>,
    #[serde(rename = "Date")]
    pub date: Option<String>,
    #[serde(rename = "UserId")]
    pub user_id: Option<String>,
    #[serde(rename = "UserPrimaryImageTag")]
    pub user_primary_image_tag: Option<String>,
    #[serde(rename = "Severity")]
    pub severity: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PublicSystemInfo {
    #[serde(rename = "LocalAddress")]
    pub local_address: Option<String>,
    #[serde(rename = "WanAddress")]
    pub wan_address: Option<String>,
    #[serde(rename = "ServerName")]
    pub server_name: Option<String>,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "OperatingSystem")]
    pub operating_system: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct AuthenticateUser {
    #[serde(rename = "Pw")]
    pub pw: Option<String>,
    #[serde(rename = "Password")]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UpdateUserPassword {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "CurrentPw")]
    pub current_pw: Option<String>,
    #[serde(rename = "NewPw")]
    pub new_pw: Option<String>,
    #[serde(rename = "ResetPassword")]
    pub reset_password: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UpdateUserEasyPassword {
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "NewPw")]
    pub new_pw: Option<String>,
    #[serde(rename = "ResetPassword")]
    pub reset_password: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ForgotPasswordPin {
    #[serde(rename = "Pin")]
    pub pin: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct UsersPinRedeemResult {
    #[serde(rename = "Success")]
    pub success: Option<bool>,
    #[serde(rename = "UsersReset")]
    pub users_reset: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ImageProviderInfo {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "SupportedImages")]
    pub supported_images: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct LibraryUpdateMediaPath {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "PathInfo")]
    pub path_info: Option<ConfigurationMediaPathInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PlaystateRequest {
    #[serde(rename = "Command")]
    pub command: Option<String>,
    #[serde(rename = "SeekPositionTicks")]
    pub seek_position_ticks: Option<i64>,
    #[serde(rename = "ControllingUserId")]
    pub controlling_user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct ConnectUserLinkResult {
    #[serde(rename = "IsPending")]
    pub is_pending: Option<bool>,
    #[serde(rename = "IsNewUserInvitation")]
    pub is_new_user_invitation: Option<bool>,
    #[serde(rename = "GuestDisplayName")]
    pub guest_display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct RemoteSubtitleInfo {
    #[serde(rename = "ThreeLetterISOLanguageName")]
    pub three_letter_iso_language_name: Option<String>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "ProviderName")]
    pub provider_name: Option<String>,
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "Format")]
    pub format: Option<String>,
    #[serde(rename = "Author")]
    pub author: Option<String>,
    #[serde(rename = "Comment")]
    pub comment: Option<String>,
    #[serde(rename = "DateCreated")]
    pub date_created: Option<String>,
    #[serde(rename = "CommunityRating")]
    pub community_rating: Option<f32>,
    #[serde(rename = "DownloadCount")]
    pub download_count: Option<i32>,
    #[serde(rename = "IsHashMatch")]
    pub is_hash_match: Option<bool>,
    #[serde(rename = "IsForced")]
    pub is_forced: Option<bool>,
}
