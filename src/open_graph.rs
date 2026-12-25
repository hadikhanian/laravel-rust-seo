//! Open Graph Protocol metadata.

use serde::Serialize;

/// Article properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgArticle {
    /// `article:published_time`.
    pub published_time: Option<String>,
    /// `article:modified_time`.
    pub modified_time: Option<String>,
    /// `article:expiration_time`.
    pub expiration_time: Option<String>,
    /// `article:author` values.
    pub authors: Vec<String>,
    /// `article:section`.
    pub section: Option<String>,
    /// `article:tag` values.
    pub tags: Vec<String>,
}

impl OgArticle {
    /// Creates empty article properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `article:published_time`.
    pub fn published_time(mut self, value: impl Into<String>) -> Self {
        self.published_time = Some(value.into());
        self
    }

    /// Sets `article:modified_time`.
    pub fn modified_time(mut self, value: impl Into<String>) -> Self {
        self.modified_time = Some(value.into());
        self
    }

    /// Sets `article:expiration_time`.
    pub fn expiration_time(mut self, value: impl Into<String>) -> Self {
        self.expiration_time = Some(value.into());
        self
    }

    /// Appends an author.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.authors.push(author.into());
        self
    }

    /// Sets `article:section`.
    pub fn section(mut self, section: impl Into<String>) -> Self {
        self.section = Some(section.into());
        self
    }

    /// Appends a tag.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
}

/// Book properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgBook {
    /// `book:author` values.
    pub authors: Vec<String>,
    /// `book:isbn`.
    pub isbn: Option<String>,
    /// `book:release_date`.
    pub release_date: Option<String>,
    /// `book:tag` values.
    pub tags: Vec<String>,
}

impl OgBook {
    /// Creates empty book properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an author.
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.authors.push(author.into());
        self
    }

    /// Sets `book:isbn`.
    pub fn isbn(mut self, isbn: impl Into<String>) -> Self {
        self.isbn = Some(isbn.into());
        self
    }

    /// Sets `book:release_date`.
    pub fn release_date(mut self, value: impl Into<String>) -> Self {
        self.release_date = Some(value.into());
        self
    }

    /// Appends a tag.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }
}

/// Profile properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgProfile {
    /// `profile:first_name`.
    pub first_name: Option<String>,
    /// `profile:last_name`.
    pub last_name: Option<String>,
    /// `profile:username`.
    pub username: Option<String>,
    /// `profile:gender`.
    pub gender: Option<String>,
}

impl OgProfile {
    /// Creates empty profile properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `profile:first_name`.
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// Sets `profile:last_name`.
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `profile:username`.
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// Sets `profile:gender`.
    pub fn gender(mut self, value: impl Into<String>) -> Self {
        self.gender = Some(value.into());
        self
    }
}

/// Product properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgProduct {
    /// `product:price:amount`.
    pub price_amount: Option<String>,
    /// `product:price:currency`.
    pub price_currency: Option<String>,
    /// `product:sale_price:amount`.
    pub sale_price_amount: Option<String>,
    /// `product:sale_price:currency`.
    pub sale_price_currency: Option<String>,
    /// `product:availability`.
    pub availability: Option<String>,
    /// `product:condition`.
    pub condition: Option<String>,
    /// `product:brand`.
    pub brand: Option<String>,
    /// `product:retailer_item_id`.
    pub retailer_item_id: Option<String>,
    /// `product:category`.
    pub category: Option<String>,
    /// `product:isbn`.
    pub isbn: Option<String>,
    /// `product:ean`.
    pub ean: Option<String>,
    /// `product:upc`.
    pub upc: Option<String>,
}

impl OgProduct {
    /// Creates empty product properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `product:price:amount`.
    pub fn price_amount(mut self, value: impl Into<String>) -> Self {
        self.price_amount = Some(value.into());
        self
    }

    /// Sets `product:price:currency`.
    pub fn price_currency(mut self, value: impl Into<String>) -> Self {
        self.price_currency = Some(value.into());
        self
    }

    /// Sets `product:sale_price:amount`.
    pub fn sale_price_amount(mut self, value: impl Into<String>) -> Self {
        self.sale_price_amount = Some(value.into());
        self
    }

    /// Sets `product:sale_price:currency`.
    pub fn sale_price_currency(mut self, value: impl Into<String>) -> Self {
        self.sale_price_currency = Some(value.into());
        self
    }

    /// Sets `product:availability`.
    pub fn availability(mut self, value: impl Into<String>) -> Self {
        self.availability = Some(value.into());
        self
    }

    /// Sets `product:condition`.
    pub fn condition(mut self, value: impl Into<String>) -> Self {
        self.condition = Some(value.into());
        self
    }

    /// Sets `product:brand`.
    pub fn brand(mut self, value: impl Into<String>) -> Self {
        self.brand = Some(value.into());
        self
    }

    /// Sets `product:retailer_item_id`.
    pub fn retailer_item_id(mut self, value: impl Into<String>) -> Self {
        self.retailer_item_id = Some(value.into());
        self
    }

    /// Sets `product:category`.
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    /// Sets `product:isbn`.
    pub fn isbn(mut self, value: impl Into<String>) -> Self {
        self.isbn = Some(value.into());
        self
    }

    /// Sets `product:ean`.
    pub fn ean(mut self, value: impl Into<String>) -> Self {
        self.ean = Some(value.into());
        self
    }

    /// Sets `product:upc`.
    pub fn upc(mut self, value: impl Into<String>) -> Self {
        self.upc = Some(value.into());
        self
    }
}

/// Music object properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgMusic {
    /// `music:duration` in seconds.
    pub duration: Option<u32>,
    /// `music:album`.
    pub album: Option<String>,
    /// `music:musician` values.
    pub musicians: Vec<String>,
    /// `music:song` values.
    pub songs: Vec<String>,
}

impl OgMusic {
    /// Creates empty music properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `music:duration` in seconds.
    pub fn duration(mut self, seconds: u32) -> Self {
        self.duration = Some(seconds);
        self
    }

    /// Sets `music:album`.
    pub fn album(mut self, album: impl Into<String>) -> Self {
        self.album = Some(album.into());
        self
    }

    /// Appends a musician.
    pub fn musician(mut self, musician: impl Into<String>) -> Self {
        self.musicians.push(musician.into());
        self
    }

    /// Appends a song.
    pub fn song(mut self, song: impl Into<String>) -> Self {
        self.songs.push(song.into());
        self
    }
}

/// Video object properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgVideoDetails {
    /// `video:actor` values.
    pub actors: Vec<String>,
    /// `video:director` values.
    pub directors: Vec<String>,
    /// `video:writer` values.
    pub writers: Vec<String>,
    /// `video:duration` in seconds.
    pub duration: Option<u32>,
    /// `video:release_date`.
    pub release_date: Option<String>,
    /// `video:tag` values.
    pub tags: Vec<String>,
    /// `video:series`.
    pub series: Option<String>,
}

impl OgVideoDetails {
    /// Creates empty video properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an actor.
    pub fn actor(mut self, actor: impl Into<String>) -> Self {
        self.actors.push(actor.into());
        self
    }

    /// Appends a director.
    pub fn director(mut self, director: impl Into<String>) -> Self {
        self.directors.push(director.into());
        self
    }

    /// Appends a writer.
    pub fn writer(mut self, writer: impl Into<String>) -> Self {
        self.writers.push(writer.into());
        self
    }

    /// Sets `video:duration` in seconds.
    pub fn duration(mut self, seconds: u32) -> Self {
        self.duration = Some(seconds);
        self
    }

    /// Sets `video:release_date`.
    pub fn release_date(mut self, value: impl Into<String>) -> Self {
        self.release_date = Some(value.into());
        self
    }

    /// Appends a tag.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Sets `video:series`.
    pub fn series(mut self, series: impl Into<String>) -> Self {
        self.series = Some(series.into());
        self
    }
}

/// Place object properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgPlace {
    /// `place:location:latitude`.
    pub latitude: Option<String>,
    /// `place:location:longitude`.
    pub longitude: Option<String>,
    /// `place:location:altitude`.
    pub altitude: Option<String>,
}

impl OgPlace {
    /// Creates empty place properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the latitude.
    pub fn latitude(mut self, value: impl Into<String>) -> Self {
        self.latitude = Some(value.into());
        self
    }

    /// Sets the longitude.
    pub fn longitude(mut self, value: impl Into<String>) -> Self {
        self.longitude = Some(value.into());
        self
    }

    /// Sets the altitude.
    pub fn altitude(mut self, value: impl Into<String>) -> Self {
        self.altitude = Some(value.into());
        self
    }
}

/// Business object properties.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OgBusiness {
    /// `business:name`.
    pub name: Option<String>,
    /// `business:contact_data:street_address`.
    pub street_address: Option<String>,
    /// `business:contact_data:locality`.
    pub locality: Option<String>,
    /// `business:contact_data:region`.
    pub region: Option<String>,
    /// `business:contact_data:postal_code`.
    pub postal_code: Option<String>,
    /// `business:contact_data:country_name`.
    pub country_name: Option<String>,
    /// `business:contact_data:phone_number`.
    pub phone_number: Option<String>,
    /// `business:contact_data:website`.
    pub website: Option<String>,
}

impl OgBusiness {
    /// Creates empty business properties.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `business:name`.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `business:contact_data:street_address`.
    pub fn street_address(mut self, value: impl Into<String>) -> Self {
        self.street_address = Some(value.into());
        self
    }

    /// Sets `business:contact_data:locality`.
    pub fn locality(mut self, value: impl Into<String>) -> Self {
        self.locality = Some(value.into());
        self
    }

    /// Sets `business:contact_data:region`.
    pub fn region(mut self, value: impl Into<String>) -> Self {
        self.region = Some(value.into());
        self
    }

    /// Sets `business:contact_data:postal_code`.
    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// Sets `business:contact_data:country_name`.
    pub fn country_name(mut self, value: impl Into<String>) -> Self {
        self.country_name = Some(value.into());
        self
    }

    /// Sets `business:contact_data:phone_number`.
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Sets `business:contact_data:website`.
    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
        self
    }
}

/// An Open Graph media object (image, video, or audio).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OgMedia {
    /// The media URL.
    pub url: String,
    /// The HTTPS secure URL.
    pub secure_url: Option<String>,
    /// The MIME type.
    pub mime_type: Option<String>,
    /// Width in pixels.
    pub width: Option<u32>,
    /// Height in pixels.
    pub height: Option<u32>,
    /// Alternative text.
    pub alt: Option<String>,
}

/// An Open Graph image.
pub type OgImage = OgMedia;
/// An Open Graph video.
pub type OgVideo = OgMedia;
/// An Open Graph audio file.
pub type OgAudio = OgMedia;

impl OgMedia {
    /// Creates a media object at `url`.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            secure_url: None,
            mime_type: None,
            width: None,
            height: None,
            alt: None,
        }
    }

    /// Sets the secure URL.
    pub fn secure_url(mut self, value: impl Into<String>) -> Self {
        self.secure_url = Some(value.into());
        self
    }

    /// Sets the MIME type.
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// Sets width and height.
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    /// Sets alt text.
    pub fn alt(mut self, value: impl Into<String>) -> Self {
        self.alt = Some(value.into());
        self
    }

    /// How much metadata this entry carries; used to keep the richer duplicate.
    pub(crate) fn richness(&self) -> usize {
        usize::from(self.secure_url.is_some())
            + usize::from(self.mime_type.is_some())
            + usize::from(self.width.is_some())
            + usize::from(self.height.is_some())
            + usize::from(self.alt.is_some())
    }

    /// Fills missing fields from `other`.
    pub(crate) fn fill_from(&mut self, other: &Self) {
        if self.secure_url.is_none() {
            self.secure_url.clone_from(&other.secure_url);
        }
        if self.mime_type.is_none() {
            self.mime_type.clone_from(&other.mime_type);
        }
        if self.width.is_none() {
            self.width = other.width;
        }
        if self.height.is_none() {
            self.height = other.height;
        }
        if self.alt.is_none() {
            self.alt.clone_from(&other.alt);
        }
    }
}

/// An Open Graph object type (`og:type`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub enum OgType {
    /// `website`.
    #[default]
    Website,
    /// `article`.
    Article(OgArticle),
    /// `book`.
    Book(OgBook),
    /// `profile`.
    Profile(OgProfile),
    /// `product`.
    Product(OgProduct),
    /// `music.song`.
    MusicSong(OgMusic),
    /// `music.album`.
    MusicAlbum(OgMusic),
    /// `music.playlist`.
    MusicPlaylist(OgMusic),
    /// `music.radio_station`.
    MusicRadioStation(OgMusic),
    /// `video.movie`.
    VideoMovie(OgVideoDetails),
    /// `video.episode`.
    VideoEpisode(OgVideoDetails),
    /// `video.tv_show`.
    VideoTvShow(OgVideoDetails),
    /// `video.other`.
    VideoOther(OgVideoDetails),
    /// `place`.
    Place(OgPlace),
    /// `business`.
    Business(OgBusiness),
    /// Any other type, written as given.
    Custom(String),
}

impl OgType {
    /// The `og:type` value.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Website => "website",
            Self::Article(_) => "article",
            Self::Book(_) => "book",
            Self::Profile(_) => "profile",
            Self::Product(_) => "product",
            Self::MusicSong(_) => "music.song",
            Self::MusicAlbum(_) => "music.album",
            Self::MusicPlaylist(_) => "music.playlist",
            Self::MusicRadioStation(_) => "music.radio_station",
            Self::VideoMovie(_) => "video.movie",
            Self::VideoEpisode(_) => "video.episode",
            Self::VideoTvShow(_) => "video.tv_show",
            Self::VideoOther(_) => "video.other",
            Self::Place(_) => "place",
            Self::Business(_) => "business",
            Self::Custom(kind) => kind,
        }
    }

    /// Whether this is the default `Website` type.
    pub fn is_website(&self) -> bool {
        matches!(self, Self::Website)
    }

    /// Type-specific properties rendered after the core `og:*` tags.
    pub fn extra_properties(&self) -> Vec<(String, String)> {
        let mut tags: Vec<(String, String)> = Vec::new();
        let mut push = |name: &str, value: Option<&String>| {
            if let Some(value) = value {
                let value = value.trim();
                if !value.is_empty() {
                    tags.push((name.to_owned(), value.to_owned()));
                }
            }
        };

        match self {
            Self::Website | Self::Custom(_) => {}
            Self::Article(article) => {
                push("article:published_time", article.published_time.as_ref());
                push("article:modified_time", article.modified_time.as_ref());
                push("article:expiration_time", article.expiration_time.as_ref());
                for author in &article.authors {
                    push("article:author", Some(author));
                }
                push("article:section", article.section.as_ref());
                for tag in &article.tags {
                    push("article:tag", Some(tag));
                }
            }
            Self::Book(book) => {
                for author in &book.authors {
                    push("book:author", Some(author));
                }
                push("book:isbn", book.isbn.as_ref());
                push("book:release_date", book.release_date.as_ref());
                for tag in &book.tags {
                    push("book:tag", Some(tag));
                }
            }
            Self::Profile(profile) => {
                push("profile:first_name", profile.first_name.as_ref());
                push("profile:last_name", profile.last_name.as_ref());
                push("profile:username", profile.username.as_ref());
                push("profile:gender", profile.gender.as_ref());
            }
            Self::Product(product) => {
                push("product:price:amount", product.price_amount.as_ref());
                push("product:price:currency", product.price_currency.as_ref());
                push(
                    "product:sale_price:amount",
                    product.sale_price_amount.as_ref(),
                );
                push(
                    "product:sale_price:currency",
                    product.sale_price_currency.as_ref(),
                );
                push("product:availability", product.availability.as_ref());
                push("product:condition", product.condition.as_ref());
                push("product:brand", product.brand.as_ref());
                push(
                    "product:retailer_item_id",
                    product.retailer_item_id.as_ref(),
                );
                push("product:category", product.category.as_ref());
                push("product:isbn", product.isbn.as_ref());
                push("product:ean", product.ean.as_ref());
                push("product:upc", product.upc.as_ref());
            }
            Self::MusicSong(music)
            | Self::MusicAlbum(music)
            | Self::MusicPlaylist(music)
            | Self::MusicRadioStation(music) => {
                if let Some(seconds) = music.duration {
                    push("music:duration", Some(&seconds.to_string()));
                }
                push("music:album", music.album.as_ref());
                for musician in &music.musicians {
                    push("music:musician", Some(musician));
                }
                for song in &music.songs {
                    push("music:song", Some(song));
                }
            }
            Self::VideoMovie(video)
            | Self::VideoEpisode(video)
            | Self::VideoTvShow(video)
            | Self::VideoOther(video) => {
                for actor in &video.actors {
                    push("video:actor", Some(actor));
                }
                for director in &video.directors {
                    push("video:director", Some(director));
                }
                for writer in &video.writers {
                    push("video:writer", Some(writer));
                }
                if let Some(seconds) = video.duration {
                    push("video:duration", Some(&seconds.to_string()));
                }
                push("video:release_date", video.release_date.as_ref());
                for tag in &video.tags {
                    push("video:tag", Some(tag));
                }
                push("video:series", video.series.as_ref());
            }
            Self::Place(place) => {
                push("place:location:latitude", place.latitude.as_ref());
                push("place:location:longitude", place.longitude.as_ref());
                push("place:location:altitude", place.altitude.as_ref());
            }
            Self::Business(business) => {
                push("business:name", business.name.as_ref());
                push(
                    "business:contact_data:street_address",
                    business.street_address.as_ref(),
                );
                push("business:contact_data:locality", business.locality.as_ref());
                push("business:contact_data:region", business.region.as_ref());
                push(
                    "business:contact_data:postal_code",
                    business.postal_code.as_ref(),
                );
                push(
                    "business:contact_data:country_name",
                    business.country_name.as_ref(),
                );
                push(
                    "business:contact_data:phone_number",
                    business.phone_number.as_ref(),
                );
                push("business:contact_data:website", business.website.as_ref());
            }
        }

        tags
    }
}

/// Open Graph metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenGraph {
    /// `og:title`.
    pub title: Option<String>,
    /// `og:description`.
    pub description: Option<String>,
    /// `og:url`.
    pub url: Option<String>,
    /// `og:site_name`.
    pub site_name: Option<String>,
    /// `og:locale`.
    pub locale: Option<String>,
    /// `og:locale:alternate` values.
    pub locale_alternate: Vec<String>,
    /// `og:determiner`.
    pub determiner: Option<String>,
    /// `fb:app_id`.
    pub fb_app_id: Option<String>,
    /// `fb:admins` values.
    pub fb_admins: Vec<String>,
    /// `og:image` entries.
    pub images: Vec<OgImage>,
    /// `og:video` entries.
    pub videos: Vec<OgVideo>,
    /// `og:audio` entries.
    pub audios: Vec<OgAudio>,
    /// `og:type`.
    pub kind: OgType,
}

impl Default for OpenGraph {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            url: None,
            site_name: None,
            locale: None,
            locale_alternate: Vec::new(),
            determiner: None,
            fb_app_id: None,
            fb_admins: Vec::new(),
            images: Vec::new(),
            videos: Vec::new(),
            audios: Vec::new(),
            kind: OgType::Website,
        }
    }
}

impl OpenGraph {
    /// Creates empty Open Graph metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `og:title`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets `og:description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets `og:url`.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Sets `og:site_name`.
    pub fn site_name(mut self, name: impl Into<String>) -> Self {
        self.site_name = Some(name.into());
        self
    }

    /// Sets `og:locale`.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Appends `og:locale:alternate`.
    pub fn locale_alternate(mut self, locale: impl Into<String>) -> Self {
        self.locale_alternate.push(locale.into());
        self
    }

    /// Sets `og:determiner`.
    pub fn determiner(mut self, determiner: impl Into<String>) -> Self {
        self.determiner = Some(determiner.into());
        self
    }

    /// Sets `fb:app_id`.
    pub fn fb_app_id(mut self, id: impl Into<String>) -> Self {
        self.fb_app_id = Some(id.into());
        self
    }

    /// Appends `fb:admins`.
    pub fn fb_admin(mut self, admin: impl Into<String>) -> Self {
        self.fb_admins.push(admin.into());
        self
    }

    /// Appends an image.
    pub fn image(mut self, image: OgImage) -> Self {
        self.images.push(image);
        self
    }

    /// Appends a video.
    pub fn video(mut self, video: OgVideo) -> Self {
        self.videos.push(video);
        self
    }

    /// Appends an audio file.
    pub fn audio(mut self, audio: OgAudio) -> Self {
        self.audios.push(audio);
        self
    }

    /// Sets `og:type`.
    pub fn kind(mut self, kind: OgType) -> Self {
        self.kind = kind;
        self
    }

    /// Whether no field or media is set.
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.description.is_none()
            && self.url.is_none()
            && self.site_name.is_none()
            && self.locale.is_none()
            && self.locale_alternate.is_empty()
            && self.determiner.is_none()
            && self.fb_app_id.is_none()
            && self.fb_admins.is_empty()
            && self.images.is_empty()
            && self.videos.is_empty()
            && self.audios.is_empty()
            && self.kind.is_website()
    }
}
