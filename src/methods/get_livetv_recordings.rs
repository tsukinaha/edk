use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as user"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordings {
    pub params: GetLivetvRecordingsParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct GetLivetvRecordingsParams {
    #[doc = "Optional filter by channel id."]
    #[serde(rename = "ChannelId")]
    pub channel_id: String,
    #[doc = "Optional filter by recording status."]
    #[serde(rename = "Status")]
    pub status: String,
    #[doc = "Optional filter by recordings that are in progress, or not."]
    #[serde(rename = "IsInProgress")]
    pub is_in_progress: Option<bool>,
    #[doc = "Optional filter by recordings belonging to a series timer"]
    #[serde(rename = "SeriesTimerId")]
    pub series_timer_id: String,
    #[doc = "Artist or AlbumArtist"]
    #[serde(rename = "ArtistType")]
    pub artist_type: String,
    #[doc = "Optional filter by maximum official rating (PG, PG-13, TV-MA, etc)."]
    #[serde(rename = "MaxOfficialRating")]
    pub max_official_rating: String,
    #[doc = "Optional filter by items with theme songs."]
    #[serde(rename = "HasThemeSong")]
    pub has_theme_song: Option<bool>,
    #[doc = "Optional filter by items with theme videos."]
    #[serde(rename = "HasThemeVideo")]
    pub has_theme_video: Option<bool>,
    #[doc = "Optional filter by items with subtitles."]
    #[serde(rename = "HasSubtitles")]
    pub has_subtitles: Option<bool>,
    #[doc = "Optional filter by items with special features."]
    #[serde(rename = "HasSpecialFeature")]
    pub has_special_feature: Option<bool>,
    #[doc = "Optional filter by items with trailers."]
    #[serde(rename = "HasTrailer")]
    pub has_trailer: Option<bool>,
    #[doc = "Optional. Return items that are siblings of a supplied item."]
    #[serde(rename = "AdjacentTo")]
    pub adjacent_to: String,
    #[doc = "Optional filter by minimum index number."]
    #[serde(rename = "MinIndexNumber")]
    pub min_index_number: Option<i32>,
    #[doc = "Optional filter by minimum number of game players."]
    #[serde(rename = "MinPlayers")]
    pub min_players: Option<i32>,
    #[doc = "Optional filter by maximum number of game players."]
    #[serde(rename = "MaxPlayers")]
    pub max_players: Option<i32>,
    #[doc = "Optional filter by parent index number."]
    #[serde(rename = "ParentIndexNumber")]
    pub parent_index_number: Option<i32>,
    #[doc = "Optional filter by items that have or do not have a parental rating"]
    #[serde(rename = "HasParentalRating")]
    pub has_parental_rating: Option<bool>,
    #[doc = "Optional filter by items that are HD or not."]
    #[serde(rename = "IsHD")]
    pub is_hd: Option<bool>,
    #[doc = "Optional. If specified, results will be filtered based on LocationType. This allows multiple, comma delimeted."]
    #[serde(rename = "LocationTypes")]
    pub location_types: String,
    #[doc = "Optional. If specified, results will be filtered based on LocationType. This allows multiple, comma delimeted."]
    #[serde(rename = "ExcludeLocationTypes")]
    pub exclude_location_types: String,
    #[doc = "Optional filter by items that are missing episodes or not."]
    #[serde(rename = "IsMissing")]
    pub is_missing: Option<bool>,
    #[doc = "Optional filter by items that are unaired episodes or not."]
    #[serde(rename = "IsUnaired")]
    pub is_unaired: Option<bool>,
    #[doc = "Optional filter by minimum community rating."]
    #[serde(rename = "MinCommunityRating")]
    pub min_community_rating: Option<f64>,
    #[doc = "Optional filter by minimum critic rating."]
    #[serde(rename = "MinCriticRating")]
    pub min_critic_rating: Option<f64>,
    #[doc = "Gets all episodes that aired during a season, including specials."]
    #[serde(rename = "AiredDuringSeason")]
    pub aired_during_season: Option<i32>,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinPremiereDate")]
    pub min_premiere_date: String,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinDateLastSaved")]
    pub min_date_last_saved: String,
    #[doc = "Optional. The minimum premiere date. Format = ISO"]
    #[serde(rename = "MinDateLastSavedForUser")]
    pub min_date_last_saved_for_user: String,
    #[doc = "Optional. The maximum premiere date. Format = ISO"]
    #[serde(rename = "MaxPremiereDate")]
    pub max_premiere_date: String,
    #[doc = "Optional filter by items that have an overview or not."]
    #[serde(rename = "HasOverview")]
    pub has_overview: Option<bool>,
    #[doc = "Optional filter by items that have an imdb id or not."]
    #[serde(rename = "HasImdbId")]
    pub has_imdb_id: Option<bool>,
    #[doc = "Optional filter by items that have a tmdb id or not."]
    #[serde(rename = "HasTmdbId")]
    pub has_tmdb_id: Option<bool>,
    #[doc = "Optional filter by items that have a tvdb id or not."]
    #[serde(rename = "HasTvdbId")]
    pub has_tvdb_id: Option<bool>,
    #[doc = "Optional. If specified, results will be filtered by exxcluding item ids. This allows multiple, comma delimeted."]
    #[serde(rename = "ExcludeItemIds")]
    pub exclude_item_ids: String,
    #[doc = "Optional. The record index to start at. All items with a lower index will be dropped from the results."]
    #[serde(rename = "StartIndex")]
    pub start_index: Option<i32>,
    #[doc = "Optional. The maximum number of records to return"]
    #[serde(rename = "Limit")]
    pub limit: Option<i32>,
    #[doc = "When searching within folders, this determines whether or not the search will be recursive. true/false"]
    #[serde(rename = "Recursive")]
    pub recursive: bool,
    #[doc = "Sort Order - Ascending,Descending"]
    #[serde(rename = "SortOrder")]
    pub sort_order: String,
    #[doc = "Specify this to localize the search to a specific item or folder. Omit to use the root"]
    #[serde(rename = "ParentId")]
    pub parent_id: String,
    #[doc = "Optional. Specify additional fields of information to return in the output. This allows multiple, comma delimeted. Options: Budget, Chapters, DateCreated, Genres, HomePageUrl, IndexOptions, MediaStreams, Overview, ParentId, Path, People, ProviderIds, PrimaryImageAspectRatio, Revenue, SortName, Studios, Taglines"]
    #[serde(rename = "Fields")]
    pub fields: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "ExcludeItemTypes")]
    pub exclude_item_types: String,
    #[doc = "Optional. If specified, results will be filtered based on item type. This allows multiple, comma delimeted."]
    #[serde(rename = "IncludeItemTypes")]
    pub include_item_types: String,
    #[doc = "Optional. If specified, result will be filtered to contain only items which match at least one of the specified IDs. Each provider ID must be in the form 'prov.id', e.g. 'imdb.tt123456'. This allows multiple, comma delimeted value pairs."]
    #[serde(rename = "AnyProviderIdEquals")]
    pub any_provider_id_equals: String,
    #[doc = "Optional. Specify additional filters to apply. This allows multiple, comma delimeted. Options: IsFolder, IsNotFolder, IsUnplayed, IsPlayed, IsFavorite, IsResumable, Likes, Dislikes"]
    #[serde(rename = "Filters")]
    pub filters: String,
    #[doc = "Optional filter by items that are marked as favorite, or not."]
    #[serde(rename = "IsFavorite")]
    pub is_favorite: Option<bool>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsMovie")]
    pub is_movie: Option<bool>,
    #[doc = "Optional filter for movies."]
    #[serde(rename = "IsSeries")]
    pub is_series: Option<bool>,
    #[doc = "Optional filter for news."]
    #[serde(rename = "IsNews")]
    pub is_news: Option<bool>,
    #[doc = "Optional filter for kids."]
    #[serde(rename = "IsKids")]
    pub is_kids: Option<bool>,
    #[doc = "Optional filter for sports."]
    #[serde(rename = "IsSports")]
    pub is_sports: Option<bool>,
    #[doc = "Optional filter by MediaType. Allows multiple, comma delimited."]
    #[serde(rename = "MediaTypes")]
    pub media_types: String,
    #[doc = "Optional. If specified, results will be filtered based on those containing image types. This allows multiple, comma delimited."]
    #[serde(rename = "ImageTypes")]
    pub image_types: String,
    #[doc = "Optional. Specify one or more sort orders, comma delimeted. Options: Album, AlbumArtist, Artist, Budget, CommunityRating, CriticRating, DateCreated, DatePlayed, PlayCount, PremiereDate, ProductionYear, SortName, Random, Revenue, Runtime"]
    #[serde(rename = "SortBy")]
    pub sort_by: String,
    #[doc = "Optional filter by items that are played, or not."]
    #[serde(rename = "IsPlayed")]
    pub is_played: Option<bool>,
    #[doc = "Optional. If specified, results will be filtered based on genre. This allows multiple, pipe delimeted."]
    #[serde(rename = "Genres")]
    pub genres: String,
    #[doc = "Optional. If specified, results will be filtered based on OfficialRating. This allows multiple, pipe delimeted."]
    #[serde(rename = "OfficialRatings")]
    pub official_ratings: String,
    #[doc = "Optional. If specified, results will be filtered based on tag. This allows multiple, pipe delimeted."]
    #[serde(rename = "Tags")]
    pub tags: String,
    #[doc = "Optional. If specified, results will be filtered based on production year. This allows multiple, comma delimeted."]
    #[serde(rename = "Years")]
    pub years: String,
    #[doc = "Optional, include image information in output"]
    #[serde(rename = "EnableImages")]
    pub enable_images: Option<bool>,
    #[doc = "Optional, include user data"]
    #[serde(rename = "EnableUserData")]
    pub enable_user_data: Option<bool>,
    #[doc = "Optional, the max number of images to return, per image type"]
    #[serde(rename = "ImageTypeLimit")]
    pub image_type_limit: Option<i32>,
    #[doc = "Optional. The image types to include in the output."]
    #[serde(rename = "EnableImageTypes")]
    pub enable_image_types: String,
    #[doc = "Optional. If specified, results will be filtered to include only those containing the specified person."]
    #[serde(rename = "Person")]
    pub person: String,
    #[doc = "Optional. If specified, results will be filtered to include only those containing the specified person."]
    #[serde(rename = "PersonIds")]
    pub person_ids: String,
    #[doc = "Optional. If specified, along with Person, results will be filtered to include only those containing the specified person and PersonType. Allows multiple, comma-delimited"]
    #[serde(rename = "PersonTypes")]
    pub person_types: String,
    #[doc = "Optional. If specified, results will be filtered based on studio. This allows multiple, pipe delimeted."]
    #[serde(rename = "Studios")]
    pub studios: String,
    #[doc = "Optional. If specified, results will be filtered based on studio. This allows multiple, pipe delimeted."]
    #[serde(rename = "StudioIds")]
    pub studio_ids: String,
    #[doc = "Optional. If specified, results will be filtered based on artist. This allows multiple, pipe delimeted."]
    #[serde(rename = "Artists")]
    pub artists: String,
    #[doc = "Optional. If specified, results will be filtered based on artist. This allows multiple, pipe delimeted."]
    #[serde(rename = "ArtistIds")]
    pub artist_ids: String,
    #[doc = "Optional. If specified, results will be filtered based on album. This allows multiple, pipe delimeted."]
    #[serde(rename = "Albums")]
    pub albums: String,
    #[doc = "Optional. If specific items are needed, specify a list of item id's to retrieve. This allows multiple, comma delimited."]
    #[serde(rename = "Ids")]
    pub ids: String,
    #[doc = "Optional filter by VideoType (videofile, dvd, bluray, iso). Allows multiple, comma delimeted."]
    #[serde(rename = "VideoTypes")]
    pub video_types: String,
    #[doc = "Optional filter by Container. Allows multiple, comma delimeted."]
    #[serde(rename = "Containers")]
    pub containers: String,
    #[doc = "Optional filter by AudioCodec. Allows multiple, comma delimeted."]
    #[serde(rename = "AudioCodecs")]
    pub audio_codecs: String,
    #[doc = "Optional filter by VideoCodec. Allows multiple, comma delimeted."]
    #[serde(rename = "VideoCodecs")]
    pub video_codecs: String,
    #[doc = "Optional filter by SubtitleCodec. Allows multiple, comma delimeted."]
    #[serde(rename = "SubtitleCodecs")]
    pub subtitle_codecs: String,
    #[doc = "Optional filter by Path."]
    #[serde(rename = "Path")]
    pub path: String,
    #[doc = "User Id"]
    #[serde(rename = "UserId")]
    pub user_id: String,
    #[doc = "Optional filter by minimum official rating (PG, PG-13, TV-MA, etc)."]
    #[serde(rename = "MinOfficialRating")]
    pub min_official_rating: String,
    #[doc = "Optional filter by items that are locked."]
    #[serde(rename = "IsLocked")]
    pub is_locked: Option<bool>,
    #[doc = "Optional filter by items that are placeholders"]
    #[serde(rename = "IsPlaceHolder")]
    pub is_place_holder: Option<bool>,
    #[doc = "Optional filter by items that have official ratings"]
    #[serde(rename = "HasOfficialRating")]
    pub has_official_rating: Option<bool>,
    #[doc = "Whether or not to hide items behind their boxsets."]
    #[serde(rename = "GroupItemsIntoCollections")]
    pub group_items_into_collections: bool,
    #[doc = "Optional filter by items that are 3D, or not."]
    #[serde(rename = "Is3D")]
    pub is3_d: Option<bool>,
    #[doc = "Optional filter by Series Status. Allows multiple, comma delimeted."]
    #[serde(rename = "SeriesStatus")]
    pub series_status: String,
    #[doc = "Optional filter by items whose name is sorted equally or greater than a given input string."]
    #[serde(rename = "NameStartsWithOrGreater")]
    pub name_starts_with_or_greater: String,
    #[doc = "Optional filter by items whose name is sorted equally than a given input string."]
    #[serde(rename = "NameStartsWith")]
    pub name_starts_with: String,
    #[doc = "Optional filter by items whose name is equally or lesser than a given input string."]
    #[serde(rename = "NameLessThan")]
    pub name_less_than: String,
}

impl Request for GetLivetvRecordings {
    type Response = ();

    type Body = ();

    type Params = GetLivetvRecordingsParams;

    const METHOD: Method = Method::GET;

    const PATH: &'static str = "/LiveTv/Recordings";

    fn params(&self) -> Option<&Self::Params> {

        Some(&self.params)
    }
}
