pub trait NotOptionToStringOrEmpty {
    fn to_string_or_empty(&self) -> String;
}

pub trait OptionToStringOrEmpty {
    fn to_string_or_empty(&self) -> String;
}

impl<T> NotOptionToStringOrEmpty for T
where
    T: ToString,
{
    fn to_string_or_empty(&self) -> String {

        self.to_string()
    }
}

impl<T> OptionToStringOrEmpty for Option<T>
where
    T: ToString,
{
    fn to_string_or_empty(&self) -> String {

        match self {
            Some(v) => v.to_string(),
            None => String::new(),
        }
    }
}

use super::types::*;

pub mod post_library_virtualfolders;

pub use post_library_virtualfolders::*;

pub mod get_artists_instantmix;

pub use get_artists_instantmix::*;

pub mod get_users_by_userid_items;

pub use get_users_by_userid_items::*;

pub mod delete_users_by_userid_playeditems_by_id;

pub use delete_users_by_userid_playeditems_by_id::*;

pub mod options_livetv_channelmappingoptions;

pub use options_livetv_channelmappingoptions::*;

pub mod get_localization_countries;

pub use get_localization_countries::*;

pub mod get_user_usage_stats_userplaylist;

pub use get_user_usage_stats_userplaylist::*;

pub mod get_albums_by_id_instantmix;

pub use get_albums_by_id_instantmix::*;

pub mod get_items_remotesearch_image;

pub use get_items_remotesearch_image::*;

pub mod get_devices_info;

pub use get_devices_info::*;

pub mod get_shows_by_id_seasons;

pub use get_shows_by_id_seasons::*;

pub mod post_items_by_id_images_by_type;

pub use post_items_by_id_images_by_type::*;

pub mod post_users_authenticatebyname;

pub use post_users_authenticatebyname::*;

pub mod get_livetv_livestreamfiles_by_id_by_container;

pub use get_livetv_livestreamfiles_by_id_by_container::*;

pub mod post_system_restart;

pub use post_system_restart::*;

pub mod delete_livetv_timers_by_id;

pub use delete_livetv_timers_by_id::*;

pub mod get_videos_by_id_subtitles_m3u8;

pub use get_videos_by_id_subtitles_m3u8::*;

pub mod head_musicgenres_by_name_images_by_type;

pub use head_musicgenres_by_name_images_by_type::*;

pub mod delete_users_by_id_connect_link;

pub use delete_users_by_id_connect_link::*;

pub mod post_items_by_id_images_by_type_by_index;

pub use post_items_by_id_images_by_type_by_index::*;

pub mod get_items_by_id_images_by_type_by_index;

pub use get_items_by_id_images_by_type_by_index::*;

pub mod get_notifications_by_userid;

pub use get_notifications_by_userid::*;

pub mod get_livetv_channelmappingoptions;

pub use get_livetv_channelmappingoptions::*;

pub mod head_livetv_channelmappingoptions;

pub use head_livetv_channelmappingoptions::*;

pub mod get_items_by_id_themesongs;

pub use get_items_by_id_themesongs::*;

pub mod get_users;

pub use get_users::*;

pub mod post_sessions_by_id_command;

pub use post_sessions_by_id_command::*;

pub mod get_environment_parentpath;

pub use get_environment_parentpath::*;

pub mod post_sessions_by_id_playing;

pub use post_sessions_by_id_playing::*;

pub mod post_sessions_playing_stopped;

pub use post_sessions_playing_stopped::*;

pub mod get_artists_by_name_images_by_type_by_index;

pub use get_artists_by_name_images_by_type_by_index::*;

pub mod post_items_remotesearch_musicalbum;

pub use post_items_remotesearch_musicalbum::*;

pub mod post_scheduledtasks_running_by_id;

pub use post_scheduledtasks_running_by_id::*;

pub mod head_videos_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer;

pub use head_videos_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer::*;

pub mod post_sync_jobs;

pub use post_sync_jobs::*;

pub mod get_items_by_id_thememedia;

pub use get_items_by_id_thememedia::*;

pub mod get_connect_pending;

pub use get_connect_pending::*;

pub mod delete_sync_jobitems_by_id;

pub use delete_sync_jobitems_by_id::*;

pub mod get_users_by_userid_views;

pub use get_users_by_userid_views::*;

pub mod put_livetv_channelmappingoptions;

pub use put_livetv_channelmappingoptions::*;

pub mod get_system_ping;

pub use get_system_ping::*;

pub mod get_gamegenres;

pub use get_gamegenres::*;

pub mod get_items_by_id_remotesearch_subtitles_by_language;

pub use get_items_by_id_remotesearch_subtitles_by_language::*;

pub mod post_sessions_by_id_users_by_userid;

pub use post_sessions_by_id_users_by_userid::*;

pub mod get_studios;

pub use get_studios::*;

pub mod get_notifications_services;

pub use get_notifications_services::*;

pub mod post_user_usage_stats_submit_custom_query;

pub use post_user_usage_stats_submit_custom_query::*;

pub mod post_dlna_profiles_by_id;

pub use post_dlna_profiles_by_id::*;

pub mod get_items_by_id_remoteimages;

pub use get_items_by_id_remoteimages::*;

pub mod get_system_logs_log;

pub use get_system_logs_log::*;

pub mod get_videos_by_id_index_bif;

pub use get_videos_by_id_index_bif::*;

pub mod get_dlna_profiles_by_id;

pub use get_dlna_profiles_by_id::*;

pub mod post_library_movies_added;

pub use post_library_movies_added::*;

pub mod post_sync_jobitems_by_id_transferred;

pub use post_sync_jobitems_by_id_transferred::*;

pub mod post_users_by_id_images_by_type;

pub use post_users_by_id_images_by_type::*;

pub mod delete_sessions_by_id_users_by_userid;

pub use delete_sessions_by_id_users_by_userid::*;

pub mod head_items_by_id_images_by_type_by_index;

pub use head_items_by_id_images_by_type_by_index::*;

pub mod delete_users_by_userid_items_by_id_rating;

pub use delete_users_by_userid_items_by_id_rating::*;

pub mod get_musicgenres_by_name;

pub use get_musicgenres_by_name::*;

pub mod post_sessions_by_id_message;

pub use post_sessions_by_id_message::*;

pub mod post_system_configuration;

pub use post_system_configuration::*;

pub mod get_sync_jobitems_by_id_additionalfiles;

pub use get_sync_jobitems_by_id_additionalfiles::*;

pub mod get_livetv_listingproviders_available;

pub use get_livetv_listingproviders_available::*;

pub mod get_users_by_userid_items_by_id;

pub use get_users_by_userid_items_by_id::*;

pub mod get_audio_stream;

pub use get_audio_stream::*;

pub mod get_items_by_id_download;

pub use get_items_by_id_download::*;

pub mod get_images_ratings;

pub use get_images_ratings::*;

pub mod post_videos_mergeversions;

pub use post_videos_mergeversions::*;

pub mod get_system_logs;

pub use get_system_logs::*;

pub mod get_scheduledtasks_by_id;

pub use get_scheduledtasks_by_id::*;

pub mod get_items_by_id_criticreviews;

pub use get_items_by_id_criticreviews::*;

pub mod get_subtitlecodecs;

pub use get_subtitlecodecs::*;

pub mod post_library_series_added;

pub use post_library_series_added::*;

pub mod head_audio_stream;

pub use head_audio_stream::*;

pub mod post_livestreams_close;

pub use post_livestreams_close::*;

pub mod post_library_virtualfolders_name;

pub use post_library_virtualfolders_name::*;

pub mod post_livetv_programs;

pub use post_livetv_programs::*;

pub mod get_livetv_recordings_folders;

pub use get_livetv_recordings_folders::*;

pub mod post_collections;

pub use post_collections::*;

pub mod get_trailers;

pub use get_trailers::*;

pub mod post_livetv_tunerhosts;

pub use post_livetv_tunerhosts::*;

pub mod delete_users_by_id;

pub use delete_users_by_id::*;

pub mod post_displaypreferences_by_displaypreferencesid;

pub use post_displaypreferences_by_displaypreferencesid::*;

pub mod post_items_remotesearch_trailer;

pub use post_items_remotesearch_trailer::*;

pub mod post_notifications_by_userid_unread;

pub use post_notifications_by_userid_unread::*;

pub mod post_library_refresh;

pub use post_library_refresh::*;

pub mod get_sync_jobitems;

pub use get_sync_jobitems::*;

pub mod get_environment_networkdevices;

pub use get_environment_networkdevices::*;

pub mod get_web_configurationpage;

pub use get_web_configurationpage::*;

pub mod get_playlists_by_id_instantmix;

pub use get_playlists_by_id_instantmix::*;

pub mod post_sync_by_itemid_status;

pub use post_sync_by_itemid_status::*;

pub mod post_users_by_id_policy;

pub use post_users_by_id_policy::*;

pub mod get_user_usage_stats_resource_usage;

pub use get_user_usage_stats_resource_usage::*;

pub mod get_notifications_types;

pub use get_notifications_types::*;

pub mod get_games_by_id_similar;

pub use get_games_by_id_similar::*;

pub mod get_dlna_by_uuid_contentdirectory_contentdirectory_xml;

pub use get_dlna_by_uuid_contentdirectory_contentdirectory_xml::*;

pub mod delete_items_by_id_images_by_type;

pub use delete_items_by_id_images_by_type::*;

pub mod get_providers_subtitles_subtitles_by_id;

pub use get_providers_subtitles_subtitles_by_id::*;

pub mod post_sessions_by_id_playing_by_command;

pub use post_sessions_by_id_playing_by_command::*;

pub mod get_dlna_by_uuid_contentdirectory_contentdirectory;

pub use get_dlna_by_uuid_contentdirectory_contentdirectory::*;

pub mod get_users_by_id;

pub use get_users_by_id::*;

pub mod post_library_media_updated;

pub use post_library_media_updated::*;

pub mod head_audio_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer;

pub use head_audio_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer::*;

pub mod get_livetv_seriestimers;

pub use get_livetv_seriestimers::*;

pub mod post_sync_offlineactions;

pub use post_sync_offlineactions::*;

pub mod post_items_remotesearch_apply_by_id;

pub use post_items_remotesearch_apply_by_id::*;

pub mod get_persons;

pub use get_persons::*;

pub mod get_genres_by_name_images_by_type_by_index;

pub use get_genres_by_name_images_by_type_by_index::*;

pub mod get_dlna_icons_by_filename;

pub use get_dlna_icons_by_filename::*;

pub mod get_devices_options;

pub use get_devices_options::*;

pub mod get_games_systemsummaries;

pub use get_games_systemsummaries::*;

pub mod get_items_by_id_ancestors;

pub use get_items_by_id_ancestors::*;

pub mod get_items_by_id_images;

pub use get_items_by_id_images::*;

pub mod get_videos_by_id_by_container;

pub use get_videos_by_id_by_container::*;

pub mod post_sessions_by_id_system_by_command;

pub use post_sessions_by_id_system_by_command::*;

pub mod post_dlna_profiles;

pub use post_dlna_profiles::*;

pub mod post_sync_jobitems_by_id_enable;

pub use post_sync_jobitems_by_id_enable::*;

pub mod get_user_usage_stats_by_userid_by_date_getitems;

pub use get_user_usage_stats_by_userid_by_date_getitems::*;

pub mod post_items_remotesearch_series;

pub use post_items_remotesearch_series::*;

pub mod delete_packages_installing_by_id;

pub use delete_packages_installing_by_id::*;

pub mod get_albums_by_id_similar;

pub use get_albums_by_id_similar::*;

pub mod post_items_by_id_remotesearch_subtitles_by_subtitleid;

pub use post_items_by_id_remotesearch_subtitles_by_subtitleid::*;

pub mod get_livetv_tunerhosts_types;

pub use get_livetv_tunerhosts_types::*;

pub mod head_studios_by_name_images_by_type_by_index;

pub use head_studios_by_name_images_by_type_by_index::*;

pub mod post_collections_by_id_items;

pub use post_collections_by_id_items::*;

pub mod get_users_by_userid_items_resume;

pub use get_users_by_userid_items_resume::*;

pub mod delete_livetv_tunerhosts;

pub use delete_livetv_tunerhosts::*;

pub mod post_sessions_capabilities;

pub use post_sessions_capabilities::*;

pub mod get_persons_by_name_images_by_type;

pub use get_persons_by_name_images_by_type::*;

pub mod post_users_forgotpassword;

pub use post_users_forgotpassword::*;

pub mod get_packages;

pub use get_packages::*;

pub mod head_audio_by_id_by_container;

pub use head_audio_by_id_by_container::*;

pub mod get_livetv_listingproviders_lineups;

pub use get_livetv_listingproviders_lineups::*;

pub mod post_sync_items_cancel;

pub use post_sync_items_cancel::*;

pub mod get_items_by_id_remoteimages_providers;

pub use get_items_by_id_remoteimages_providers::*;

pub mod delete_users_by_id_images_by_type;

pub use delete_users_by_id_images_by_type::*;

pub mod post_livetv_timers;

pub use post_livetv_timers::*;

pub mod get_branding_configuration;

pub use get_branding_configuration::*;

pub mod get_images_remote;

pub use get_images_remote::*;

pub mod get_localization_parentalratings;

pub use get_localization_parentalratings::*;

pub mod get_shows_nextup;

pub use get_shows_nextup::*;

pub mod post_system_shutdown;

pub use post_system_shutdown::*;

pub mod post_items_remotesearch_musicartist;

pub use post_items_remotesearch_musicartist::*;

pub mod get_items_by_id_instantmix;

pub use get_items_by_id_instantmix::*;

pub mod get_livetv_programs_by_id;

pub use get_livetv_programs_by_id::*;

pub mod get_branding_css;

pub use get_branding_css::*;

pub mod get_livetv_channels_by_id;

pub use get_livetv_channels_by_id::*;

pub mod post_livetv_listingproviders;

pub use post_livetv_listingproviders::*;

pub mod get_users_public;

pub use get_users_public::*;

pub mod get_items_file;

pub use get_items_file::*;

pub mod post_devices_options;

pub use post_devices_options::*;

pub mod get_localization_cultures;

pub use get_localization_cultures::*;

pub mod delete_livetv_seriestimers_by_id;

pub use delete_livetv_seriestimers_by_id::*;

pub mod get_livetv_timers_defaults;

pub use get_livetv_timers_defaults::*;

pub mod get_musicgenres_by_name_instantmix;

pub use get_musicgenres_by_name_instantmix::*;

pub mod delete_playlists_by_id_items;

pub use delete_playlists_by_id_items::*;

pub mod get_system_configuration_by_key;

pub use get_system_configuration_by_key::*;

pub mod get_connect_exchange;

pub use get_connect_exchange::*;

pub mod get_trailers_by_id_similar;

pub use get_trailers_by_id_similar::*;

pub mod get_devices_camerauploads;

pub use get_devices_camerauploads::*;

pub mod post_library_virtualfolders_paths_update;

pub use post_library_virtualfolders_paths_update::*;

pub mod get_sync_jobitems_by_id_file;

pub use get_sync_jobitems_by_id_file::*;

pub mod get_user_usage_stats_user_manage_by_action_by_id;

pub use get_user_usage_stats_user_manage_by_action_by_id::*;

pub mod get_livetv_tunerhosts;

pub use get_livetv_tunerhosts::*;

pub mod post_notifications_admin;

pub use post_notifications_admin::*;

pub mod get_audio_by_id_main_m3u8;

pub use get_audio_by_id_main_m3u8::*;

pub mod delete_users_by_id_images_by_type_by_index;

pub use delete_users_by_id_images_by_type_by_index::*;

pub mod post_scheduledtasks_by_id_triggers;

pub use post_scheduledtasks_by_id_triggers::*;

pub mod get_images_mediainfo;

pub use get_images_mediainfo::*;

pub mod get_user_usage_stats_tvshowsreport;

pub use get_user_usage_stats_tvshowsreport::*;

pub mod post_plugins_by_id_configuration;

pub use post_plugins_by_id_configuration::*;

pub mod get_shows_by_id_similar;

pub use get_shows_by_id_similar::*;

pub mod get_localization_options;

pub use get_localization_options::*;

pub mod delete_videos_activeencodings;

pub use delete_videos_activeencodings::*;

pub mod post_users_by_id_easypassword;

pub use post_users_by_id_easypassword::*;

pub mod get_users_by_id_images_by_type_by_index;

pub use get_users_by_id_images_by_type_by_index::*;

pub mod get_search_hints;

pub use get_search_hints::*;

pub mod delete_sync_by_targetid_items;

pub use delete_sync_by_targetid_items::*;

pub mod delete_videos_by_id_subtitles_by_index;

pub use delete_videos_by_id_subtitles_by_index::*;

pub mod get_livetv_recordings_groups;

pub use get_livetv_recordings_groups::*;

pub mod get_videos_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer;

pub use get_videos_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer::*;

pub mod post_dlna_by_uuid_connectionmanager_control;

pub use post_dlna_by_uuid_connectionmanager_control::*;

pub mod get_items_counts;

pub use get_items_counts::*;

pub mod get_system_activitylog_entries;

pub use get_system_activitylog_entries::*;

pub mod get_videos_by_id_live_m3u8;

pub use get_videos_by_id_live_m3u8::*;

pub mod get_dlna_profileinfos;

pub use get_dlna_profileinfos::*;

pub mod post_playlists_by_id_items_by_itemid_move_by_newindex;

pub use post_playlists_by_id_items_by_itemid_move_by_newindex::*;

pub mod post_sessions_playing_progress;

pub use post_sessions_playing_progress::*;

pub mod head_gamegenres_by_name_images_by_type;

pub use head_gamegenres_by_name_images_by_type::*;

pub mod get_images_general;

pub use get_images_general::*;

pub mod post_livetv_channelmappingoptions;

pub use post_livetv_channelmappingoptions::*;

pub mod get_user_usage_stats_moviesreport;

pub use get_user_usage_stats_moviesreport::*;

pub mod delete_livetv_recordings_by_id;

pub use delete_livetv_recordings_by_id::*;

pub mod delete_users_by_userid_favoriteitems_by_id;

pub use delete_users_by_userid_favoriteitems_by_id::*;

pub mod post_livetv_timers_by_id;

pub use post_livetv_timers_by_id::*;

pub mod get_officialratings;

pub use get_officialratings::*;

pub mod head_studios_by_name_images_by_type;

pub use head_studios_by_name_images_by_type::*;

pub mod head_items_by_id_images_by_type_by_index_by_tag_by_format_by_maxwidth_by_maxheight_by_percentplayed_by_unplayedcount;

pub use head_items_by_id_images_by_type_by_index_by_tag_by_format_by_maxwidth_by_maxheight_by_percentplayed_by_unplayedcount :: * ;

pub mod head_persons_by_name_images_by_type_by_index;

pub use head_persons_by_name_images_by_type_by_index::*;

pub mod get_channels_by_id_items;

pub use get_channels_by_id_items::*;

pub mod get_user_usage_stats_durationhistogramreport;

pub use get_user_usage_stats_durationhistogramreport::*;

pub mod get_news_product;

pub use get_news_product::*;

pub mod get_shows_upcoming;

pub use get_shows_upcoming::*;

pub mod delete_livetv_channelmappingoptions;

pub use delete_livetv_channelmappingoptions::*;

pub mod delete_plugins_by_id;

pub use delete_plugins_by_id::*;

pub mod get_system_configuration;

pub use get_system_configuration::*;

pub mod get_user_usage_stats_playactivity;

pub use get_user_usage_stats_playactivity::*;

pub mod get_items_by_id_images_by_type_by_index_by_tag_by_format_by_maxwidth_by_maxheight_by_percentplayed_by_unplayedcount;

pub use get_items_by_id_images_by_type_by_index_by_tag_by_format_by_maxwidth_by_maxheight_by_percentplayed_by_unplayedcount :: * ;

pub mod get_artists_by_name_images_by_type;

pub use get_artists_by_name_images_by_type::*;

pub mod post_system_ping;

pub use post_system_ping::*;

pub mod head_items_by_id_images_by_type;

pub use head_items_by_id_images_by_type::*;

pub mod get_years;

pub use get_years::*;

pub mod get_displaypreferences_by_id;

pub use get_displaypreferences_by_id::*;

pub mod get_items_filters;

pub use get_items_filters::*;

pub mod get_library_physicalpaths;

pub use get_library_physicalpaths::*;

pub mod get_persons_by_name;

pub use get_persons_by_name::*;

pub mod get_sync_options;

pub use get_sync_options::*;

pub mod get_library_selectablemediafolders;

pub use get_library_selectablemediafolders::*;

pub mod post_items_by_id_refresh;

pub use post_items_by_id_refresh::*;

pub mod post_library_virtualfolders_libraryoptions;

pub use post_library_virtualfolders_libraryoptions::*;

pub mod get_livetv_recordings_groups_by_id;

pub use get_livetv_recordings_groups_by_id::*;

pub mod get_users_by_userid_items_by_id_specialfeatures;

pub use get_users_by_userid_items_by_id_specialfeatures::*;

pub mod get_devices;

pub use get_devices::*;

pub mod get_shows_by_id_episodes;

pub use get_shows_by_id_episodes::*;

pub mod post_users_by_id;

pub use post_users_by_id::*;

pub mod get_videos_by_id_master_m3u8;

pub use get_videos_by_id_master_m3u8::*;

pub mod get_livetv_recordings;

pub use get_livetv_recordings::*;

pub mod post_sessions_playing_ping;

pub use post_sessions_playing_ping::*;

pub mod head_genres_by_name_images_by_type;

pub use head_genres_by_name_images_by_type::*;

pub mod get_musicgenres_by_name_images_by_type;

pub use get_musicgenres_by_name_images_by_type::*;

pub mod head_persons_by_name_images_by_type;

pub use head_persons_by_name_images_by_type::*;

pub mod get_users_by_userid_items_by_id_localtrailers;

pub use get_users_by_userid_items_by_id_localtrailers::*;

pub mod get_livetv_channels;

pub use get_livetv_channels::*;

pub mod post_users_by_id_password;

pub use post_users_by_id_password::*;

pub mod get_users_by_userid_items_by_id_intros;

pub use get_users_by_userid_items_by_id_intros::*;

pub mod get_packages_updates;

pub use get_packages_updates::*;

pub mod get_audio_by_id_stream;

pub use get_audio_by_id_stream::*;

pub mod post_livetv_seriestimers;

pub use post_livetv_seriestimers::*;

pub mod get_reports_activities;

pub use get_reports_activities::*;

pub mod post_library_movies_updated;

pub use post_library_movies_updated::*;

pub mod delete_sync_jobs_by_id;

pub use delete_sync_jobs_by_id::*;

pub mod get_audiocodecs;

pub use get_audiocodecs::*;

pub mod head_videos_by_id_by_container;

pub use head_videos_by_id_by_container::*;

pub mod get_items_by_id_images_by_type;

pub use get_items_by_id_images_by_type::*;

pub mod post_livestreams_open;

pub use post_livestreams_open::*;

pub mod post_livetv_channelmappings;

pub use post_livetv_channelmappings::*;

pub mod post_users_new;

pub use post_users_new::*;

pub mod post_items_remotesearch_musicvideo;

pub use post_items_remotesearch_musicvideo::*;

pub mod get_livetv_programs;

pub use get_livetv_programs::*;

pub mod get_studios_by_name;

pub use get_studios_by_name::*;

pub mod get_system_info;

pub use get_system_info::*;

pub mod delete_library_virtualfolders_paths;

pub use delete_library_virtualfolders_paths::*;

pub mod get_swagger;

pub use get_swagger::*;

pub mod get_environment_directorycontents;

pub use get_environment_directorycontents::*;

pub mod get_sync_targets;

pub use get_sync_targets::*;

pub mod get_encoding_codecconfiguration_defaults;

pub use get_encoding_codecconfiguration_defaults::*;

pub mod get_items_by_id_themevideos;

pub use get_items_by_id_themevideos::*;

pub mod get_sessions;

pub use get_sessions::*;

pub mod post_items_by_itemid;

pub use post_items_by_itemid::*;

pub mod get_library_mediafolders;

pub use get_library_mediafolders::*;

pub mod get_user_usage_stats_session_list;

pub use get_user_usage_stats_session_list::*;

pub mod get_user_usage_stats_type_filter_list;

pub use get_user_usage_stats_type_filter_list::*;

pub mod get_audio_by_id_by_container;

pub use get_audio_by_id_by_container::*;

pub mod get_dlna_by_uuid_description_xml;

pub use get_dlna_by_uuid_description_xml::*;

pub mod get_livetv_tuners_discvover;

pub use get_livetv_tuners_discvover::*;

pub mod get_livetv_timers_by_id;

pub use get_livetv_timers_by_id::*;

pub mod get_sync_items_ready;

pub use get_sync_items_ready::*;

pub mod get_user_usage_stats_by_breakdowntype_breakdownreport;

pub use get_user_usage_stats_by_breakdowntype_breakdownreport::*;

pub mod get_dlna_by_uuid_connectionmanager_connectionmanager_xml;

pub use get_dlna_by_uuid_connectionmanager_connectionmanager_xml::*;

pub mod get_artists_albumartists;

pub use get_artists_albumartists::*;

pub mod get_images_mediainfo_by_theme_by_name;

pub use get_images_mediainfo_by_theme_by_name::*;

pub mod get_branding_css_css;

pub use get_branding_css_css::*;

pub mod post_sessions_by_id_command_by_command;

pub use post_sessions_by_id_command_by_command::*;

pub mod get_videos_by_id_main_m3u8;

pub use get_videos_by_id_main_m3u8::*;

pub mod get_items_filters2;

pub use get_items_filters2::*;

pub mod post_items_remotesearch_movie;

pub use post_items_remotesearch_movie::*;

pub mod get_dlna_by_uuid_icons_by_filename;

pub use get_dlna_by_uuid_icons_by_filename::*;

pub mod get_images_ratings_by_theme_by_name;

pub use get_images_ratings_by_theme_by_name::*;

pub mod get_users_by_userid_items_root;

pub use get_users_by_userid_items_root::*;

pub mod post_sync_jobs_by_id;

pub use post_sync_jobs_by_id::*;

pub mod head_users_by_id_images_by_type;

pub use head_users_by_id_images_by_type::*;

pub mod head_genres_by_name_images_by_type_by_index;

pub use head_genres_by_name_images_by_type_by_index::*;

pub mod get_musicgenres_by_name_images_by_type_by_index;

pub use get_musicgenres_by_name_images_by_type_by_index::*;

pub mod get_persons_by_name_images_by_type_by_index;

pub use get_persons_by_name_images_by_type_by_index::*;

pub mod post_library_virtualfolders_paths;

pub use post_library_virtualfolders_paths::*;

pub mod get_livetv_liverecordings_by_id_stream;

pub use get_livetv_liverecordings_by_id_stream::*;

pub mod get_items;

pub use get_items::*;

pub mod get_scheduledtasks;

pub use get_scheduledtasks::*;

pub mod head_videos_by_id_stream;

pub use head_videos_by_id_stream::*;

pub mod get_dlna_by_uuid_description;

pub use get_dlna_by_uuid_description::*;

pub mod post_users_by_userid_playeditems_by_id;

pub use post_users_by_userid_playeditems_by_id::*;

pub mod get_openapi_json;

pub use get_openapi_json::*;

pub mod get_livetv_guideinfo;

pub use get_livetv_guideinfo::*;

pub mod get_songs_by_id_instantmix;

pub use get_songs_by_id_instantmix::*;

pub mod post_sync_jobitems_by_id_markforremoval;

pub use post_sync_jobitems_by_id_markforremoval::*;

pub mod head_users_by_id_images_by_type_by_index;

pub use head_users_by_id_images_by_type_by_index::*;

pub mod get_playback_bitratetest;

pub use get_playback_bitratetest::*;

pub mod post_environment_validatepath;

pub use post_environment_validatepath::*;

pub mod get_web_configurationpages;

pub use get_web_configurationpages::*;

pub mod get_system_info_public;

pub use get_system_info_public::*;

pub mod get_user_usage_stats_hourlyreport;

pub use get_user_usage_stats_hourlyreport::*;

pub mod get_encoding_codecinformation_video;

pub use get_encoding_codecinformation_video::*;

pub mod post_notifications_by_userid_read;

pub use post_notifications_by_userid_read::*;

pub mod get_environment_networkshares;

pub use get_environment_networkshares::*;

pub mod get_livetv_recordings_series;

pub use get_livetv_recordings_series::*;

pub mod post_sessions_capabilities_full;

pub use post_sessions_capabilities_full::*;

pub mod get_videos_by_id_additionalparts;

pub use get_videos_by_id_additionalparts::*;

pub mod patch_livetv_channelmappings;

pub use patch_livetv_channelmappings::*;

pub mod post_items_remotesearch_boxset;

pub use post_items_remotesearch_boxset::*;

pub mod post_users_by_userid_playingitems_by_id_progress;

pub use post_users_by_userid_playingitems_by_id_progress::*;

pub mod post_users_by_id_images_by_type_by_index;

pub use post_users_by_id_images_by_type_by_index::*;

pub mod get_packages_by_name;

pub use get_packages_by_name::*;

pub mod get_items_by_id_playbackinfo;

pub use get_items_by_id_playbackinfo::*;

pub mod get_livetv_timers;

pub use get_livetv_timers::*;

pub mod post_user_usage_stats_import_backup;

pub use post_user_usage_stats_import_backup::*;

pub mod get_livetv_channelmappings;

pub use get_livetv_channelmappings::*;

pub mod get_musicgenres;

pub use get_musicgenres::*;

pub mod head_audio_by_id_stream;

pub use head_audio_by_id_stream::*;

pub mod get_containers;

pub use get_containers::*;

pub mod get_sync_jobs_by_id;

pub use get_sync_jobs_by_id::*;

pub mod get_user_usage_stats_user_activity;

pub use get_user_usage_stats_user_activity::*;

pub mod post_users_by_id_authenticate;

pub use post_users_by_id_authenticate::*;

pub mod get_playlists_by_id_items;

pub use get_playlists_by_id_items::*;

pub mod post_items_by_id_images_by_type_by_index_index;

pub use post_items_by_id_images_by_type_by_index_index::*;

pub mod get_plugins;

pub use get_plugins::*;

pub mod get_gamegenres_by_name_images_by_type;

pub use get_gamegenres_by_name_images_by_type::*;

pub mod head_livetv_channelmappings;

pub use head_livetv_channelmappings::*;

pub mod get_environment_drives;

pub use get_environment_drives::*;

pub mod post_users_by_userid_playingitems_by_id;

pub use post_users_by_userid_playingitems_by_id::*;

pub mod get_items_prefixes;

pub use get_items_prefixes::*;

pub mod get_artists_by_id_similar;

pub use get_artists_by_id_similar::*;

pub mod post_notification_smtp_test_by_userid;

pub use post_notification_smtp_test_by_userid::*;

pub mod get_livetv_info;

pub use get_livetv_info::*;

pub mod post_packages_installed_by_name;

pub use post_packages_installed_by_name::*;

pub mod get_gamegenres_by_name_images_by_type_by_index;

pub use get_gamegenres_by_name_images_by_type_by_index::*;

pub mod get_images_general_by_name_by_type;

pub use get_images_general_by_name_by_type::*;

pub mod get_movies_recommendations;

pub use get_movies_recommendations::*;

pub mod get_users_by_userid_items_latest;

pub use get_users_by_userid_items_latest::*;

pub mod post_devices_camerauploads;

pub use post_devices_camerauploads::*;

pub mod get_videos_by_id_by_mediasourceid_subtitles_by_index_by_format;

pub use get_videos_by_id_by_mediasourceid_subtitles_by_index_by_format::*;

pub mod get_videos_by_id_by_mediasourceid_subtitles_by_index_by_startpositionticks_by_format;

pub use get_videos_by_id_by_mediasourceid_subtitles_by_index_by_startpositionticks_by_format::*;

pub mod post_items_remotesearch_person;

pub use post_items_remotesearch_person::*;

pub mod get_users_by_userid_suggestions;

pub use get_users_by_userid_suggestions::*;

pub mod get_plugins_by_id_thumb;

pub use get_plugins_by_id_thumb::*;

pub mod post_sessions_logout;

pub use post_sessions_logout::*;

pub mod delete_items;

pub use delete_items::*;

pub mod delete_dlna_profiles_by_id;

pub use delete_dlna_profiles_by_id::*;

pub mod post_sessions_by_id_viewing;

pub use post_sessions_by_id_viewing::*;

pub mod post_sync_data;

pub use post_sync_data::*;

pub mod post_system_configuration_by_key;

pub use post_system_configuration_by_key::*;

pub mod post_users_by_userid_favoriteitems_by_id;

pub use post_users_by_userid_favoriteitems_by_id::*;

pub mod delete_users_by_userid_playingitems_by_id;

pub use delete_users_by_userid_playingitems_by_id::*;

pub mod get_musicgenres_instantmix;

pub use get_musicgenres_instantmix::*;

pub mod delete_devices;

pub use delete_devices::*;

pub mod delete_livetv_listingproviders;

pub use delete_livetv_listingproviders::*;

pub mod head_artists_by_name_images_by_type_by_index;

pub use head_artists_by_name_images_by_type_by_index::*;

pub mod post_items_remotesearch_book;

pub use post_items_remotesearch_book::*;

pub mod get_studios_by_name_images_by_type_by_index;

pub use get_studios_by_name_images_by_type_by_index::*;

pub mod get_videos_by_id_stream;

pub use get_videos_by_id_stream::*;

pub mod get_system_endpoint;

pub use get_system_endpoint::*;

pub mod post_users_by_userid_items_by_id_rating;

pub use post_users_by_userid_items_by_id_rating::*;

pub mod post_users_forgotpassword_pin;

pub use post_users_forgotpassword_pin::*;

pub mod get_genres_by_name_images_by_type;

pub use get_genres_by_name_images_by_type::*;

pub mod head_audio_by_id_master_m3u8;

pub use head_audio_by_id_master_m3u8::*;

pub mod get_reports_items_download;

pub use get_reports_items_download::*;

pub mod get_dlna_by_uuid_connectionmanager_connectionmanager;

pub use get_dlna_by_uuid_connectionmanager_connectionmanager::*;

pub mod get_user_usage_stats_save_backup;

pub use get_user_usage_stats_save_backup::*;

pub mod get_library_virtualfolders;

pub use get_library_virtualfolders::*;

pub mod get_user_usage_stats_load_backup;

pub use get_user_usage_stats_load_backup::*;

pub mod get_tags;

pub use get_tags::*;

pub mod post_livestreams_mediainfo;

pub use post_livestreams_mediainfo::*;

pub mod patch_livetv_channelmappingoptions;

pub use patch_livetv_channelmappingoptions::*;

pub mod delete_auth_keys_by_key;

pub use delete_auth_keys_by_key::*;

pub mod get_studios_by_name_images_by_type;

pub use get_studios_by_name_images_by_type::*;

pub mod post_sync_jobitems_by_id_unmarkforremoval;

pub use post_sync_jobitems_by_id_unmarkforremoval::*;

pub mod post_playlists;

pub use post_playlists::*;

pub mod delete_library_virtualfolders;

pub use delete_library_virtualfolders::*;

pub mod get_movies_by_id_similar;

pub use get_movies_by_id_similar::*;

pub mod get_libraries_availableoptions;

pub use get_libraries_availableoptions::*;

pub mod get_livetv_seriestimers_by_id;

pub use get_livetv_seriestimers_by_id::*;

pub mod get_livetv_listingproviders_default;

pub use get_livetv_listingproviders_default::*;

pub mod get_audio_by_id_master_m3u8;

pub use get_audio_by_id_master_m3u8::*;

pub mod head_gamegenres_by_name_images_by_type_by_index;

pub use head_gamegenres_by_name_images_by_type_by_index::*;

pub mod head_videos_by_id_master_m3u8;

pub use head_videos_by_id_master_m3u8::*;

pub mod get_livetv_listingproviders_schedulesdirect_countries;

pub use get_livetv_listingproviders_schedulesdirect_countries::*;

pub mod get_livetv_programs_recommended;

pub use get_livetv_programs_recommended::*;

pub mod get_environment_defaultdirectorybrowser;

pub use get_environment_defaultdirectorybrowser::*;

pub mod get_auth_keys;

pub use get_auth_keys::*;

pub mod post_sessions_playing;

pub use post_sessions_playing::*;

pub mod post_livetv_seriestimers_by_id;

pub use post_livetv_seriestimers_by_id::*;

pub mod get_notifications_by_userid_summary;

pub use get_notifications_by_userid_summary::*;

pub mod get_videocodecs;

pub use get_videocodecs::*;

pub mod get_swagger_json;

pub use get_swagger_json::*;

pub mod get_items_by_itemid_metadataeditor;

pub use get_items_by_itemid_metadataeditor::*;

pub mod get_system_wakeonlaninfo;

pub use get_system_wakeonlaninfo::*;

pub mod get_items_by_id_deleteinfo;

pub use get_items_by_id_deleteinfo::*;

pub mod get_items_by_id_similar;

pub use get_items_by_id_similar::*;

pub mod get_channels;

pub use get_channels::*;

pub mod get_items_by_id_thumbnailset;

pub use get_items_by_id_thumbnailset::*;

pub mod delete_videos_by_id_alternatesources;

pub use delete_videos_by_id_alternatesources::*;

pub mod get_user_usage_stats_process_list;

pub use get_user_usage_stats_process_list::*;

pub mod get_openapi;

pub use get_openapi::*;

pub mod get_channels_items_latest;

pub use get_channels_items_latest::*;

pub mod delete_livetv_channelmappings;

pub use delete_livetv_channelmappings::*;

pub mod get_audio_by_id_universal;

pub use get_audio_by_id_universal::*;

pub mod delete_collections_by_id_items;

pub use delete_collections_by_id_items::*;

pub mod get_items_by_id_externalidinfos;

pub use get_items_by_id_externalidinfos::*;

pub mod post_library_series_updated;

pub use post_library_series_updated::*;

pub mod delete_scheduledtasks_running_by_id;

pub use delete_scheduledtasks_running_by_id::*;

pub mod get_users_by_userid_groupingoptions;

pub use get_users_by_userid_groupingoptions::*;

pub mod head_artists_by_name_images_by_type;

pub use head_artists_by_name_images_by_type::*;

pub mod post_items_by_id_remoteimages_download;

pub use post_items_by_id_remoteimages_download::*;

pub mod get_users_by_id_images_by_type;

pub use get_users_by_id_images_by_type::*;

pub mod get_reports_headers;

pub use get_reports_headers::*;

pub mod get_reports_items;

pub use get_reports_items::*;

pub mod get_livetv_listingproviders;

pub use get_livetv_listingproviders::*;

pub mod get_user_usage_stats_user_list;

pub use get_user_usage_stats_user_list::*;

pub mod head_audio_by_id_universal;

pub use head_audio_by_id_universal::*;

pub mod get_artists_by_name;

pub use get_artists_by_name::*;

pub mod get_plugins_by_id_configuration;

pub use get_plugins_by_id_configuration::*;

pub mod post_livetv_tuners_by_id_reset;

pub use post_livetv_tuners_by_id_reset::*;

pub mod get_dlna_profiles_default;

pub use get_dlna_profiles_default::*;

pub mod get_items_by_id_file;

pub use get_items_by_id_file::*;

pub mod get_audio_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer;

pub use get_audio_by_id_hls1_by_playlistid_by_segmentid_by_segmentcontainer::*;

pub mod get_genres_by_name;

pub use get_genres_by_name::*;

pub mod get_auth_providers;

pub use get_auth_providers::*;

pub mod delete_items_by_id_images_by_type_by_index;

pub use delete_items_by_id_images_by_type_by_index::*;

pub mod post_items_by_id_playbackinfo;

pub use post_items_by_id_playbackinfo::*;

pub mod post_items_remotesearch_game;

pub use post_items_remotesearch_game::*;

pub mod post_users_by_id_configuration;

pub use post_users_by_id_configuration::*;

pub mod post_users_by_id_connect_link;

pub use post_users_by_id_connect_link::*;

pub mod delete_items_by_id;

pub use delete_items_by_id::*;

pub mod head_musicgenres_by_name_images_by_type_by_index;

pub use head_musicgenres_by_name_images_by_type_by_index::*;

pub mod get_videos_by_id_hls_by_playlistid_by_segmentid_by_segmentcontainer;

pub use get_videos_by_id_hls_by_playlistid_by_segmentid_by_segmentcontainer::*;

pub mod post_auth_keys;

pub use post_auth_keys::*;

pub mod post_playlists_by_id_items;

pub use post_playlists_by_id_items::*;

pub mod put_livetv_channelmappings;

pub use put_livetv_channelmappings::*;

pub mod post_dlna_by_uuid_contentdirectory_control;

pub use post_dlna_by_uuid_contentdirectory_control::*;

pub mod get_gamegenres_by_name;

pub use get_gamegenres_by_name::*;

pub mod options_livetv_channelmappings;

pub use options_livetv_channelmappings::*;

pub mod get_genres;

pub use get_genres::*;

pub mod get_artists_prefixes;

pub use get_artists_prefixes::*;

pub mod get_sync_jobs;

pub use get_sync_jobs::*;

pub mod get_livetv_recordings_by_id;

pub use get_livetv_recordings_by_id::*;

pub mod get_artists;

pub use get_artists::*;
