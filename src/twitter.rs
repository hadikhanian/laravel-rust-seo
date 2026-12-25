//! Twitter/X Card metadata.

use serde::Serialize;

/// A Twitter Player card's embedded player details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TwitterPlayer {
    /// The HTTPS URL of the player iframe.
    pub url: String,
    /// Player width in pixels.
    pub width: u32,
    /// Player height in pixels.
    pub height: u32,
    /// Optional stream URL.
    pub stream: Option<String>,
    /// Optional MIME type of the stream, such as `video/mp4`.
    pub stream_content_type: Option<String>,
}

impl TwitterPlayer {
    /// Creates a player card payload.
    pub fn new(url: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            url: url.into(),
            width,
            height,
            stream: None,
            stream_content_type: None,
        }
    }

    /// Sets `twitter:player:stream`.
    pub fn stream(mut self, stream: impl Into<String>) -> Self {
        self.stream = Some(stream.into());
        self
    }

    /// Sets `twitter:player:stream:content_type`.
    pub fn stream_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.stream_content_type = Some(content_type.into());
        self
    }
}

/// An app store entry for a Twitter App card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TwitterAppTarget {
    /// Optional app name.
    pub name: Option<String>,
    /// The app ID in the store.
    pub id: String,
    /// Optional deep-link URL.
    pub url: Option<String>,
}

impl TwitterAppTarget {
    /// Creates an app target from its store ID.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            name: None,
            id: id.into(),
            url: None,
        }
    }

    /// Sets the app name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the app URL.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }
}

/// A Twitter App card payload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct TwitterApp {
    /// Optional two-letter country code.
    pub country: Option<String>,
    /// iPhone app target.
    pub iphone: Option<TwitterAppTarget>,
    /// iPad app target.
    pub ipad: Option<TwitterAppTarget>,
    /// Google Play target.
    pub googleplay: Option<TwitterAppTarget>,
}

impl TwitterApp {
    /// Creates an empty app card payload.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `twitter:app:country`.
    pub fn country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// Sets the iPhone target.
    pub fn iphone(mut self, target: TwitterAppTarget) -> Self {
        self.iphone = Some(target);
        self
    }

    /// Sets the iPad target.
    pub fn ipad(mut self, target: TwitterAppTarget) -> Self {
        self.ipad = Some(target);
        self
    }

    /// Sets the Google Play target.
    pub fn googleplay(mut self, target: TwitterAppTarget) -> Self {
        self.googleplay = Some(target);
        self
    }
}

/// The `twitter:card` type and its card-specific details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum TwitterCardKind {
    /// `summary`.
    Summary,
    /// `summary_large_image`.
    SummaryLargeImage,
    /// `player` with player details.
    Player(TwitterPlayer),
    /// `app` with app details.
    App(TwitterApp),
}

impl TwitterCardKind {
    /// The `twitter:card` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::SummaryLargeImage => "summary_large_image",
            Self::Player(_) => "player",
            Self::App(_) => "app",
        }
    }
}

/// Twitter/X Card metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TwitterCard {
    /// The card type.
    pub card: TwitterCardKind,
    /// `twitter:site` handle.
    pub site: Option<String>,
    /// `twitter:site:id`.
    pub site_id: Option<String>,
    /// `twitter:creator` handle.
    pub creator: Option<String>,
    /// `twitter:creator:id`.
    pub creator_id: Option<String>,
    /// `twitter:title`.
    pub title: Option<String>,
    /// `twitter:description`.
    pub description: Option<String>,
    /// `twitter:image`.
    pub image: Option<String>,
    /// `twitter:image:alt`.
    pub image_alt: Option<String>,
    /// Label/data pairs rendered as `twitter:label1`/`twitter:data1`, then
    /// `twitter:label2`/`twitter:data2`, and so on.
    pub labels: Vec<(String, String)>,
}

impl Default for TwitterCard {
    fn default() -> Self {
        Self {
            card: TwitterCardKind::SummaryLargeImage,
            site: None,
            site_id: None,
            creator: None,
            creator_id: None,
            title: None,
            description: None,
            image: None,
            image_alt: None,
            labels: Vec::new(),
        }
    }
}

impl TwitterCard {
    /// Creates a card with the given kind.
    pub fn new(card: TwitterCardKind) -> Self {
        Self {
            card,
            ..Self::default()
        }
    }

    /// Uses the `summary` card.
    pub fn summary() -> Self {
        Self::new(TwitterCardKind::Summary)
    }

    /// Uses the `summary_large_image` card.
    pub fn summary_large_image() -> Self {
        Self::new(TwitterCardKind::SummaryLargeImage)
    }

    /// Uses the `player` card with the given player.
    pub fn player(player: TwitterPlayer) -> Self {
        Self::new(TwitterCardKind::Player(player))
    }

    /// Uses the `app` card with the given app.
    pub fn app(app: TwitterApp) -> Self {
        Self::new(TwitterCardKind::App(app))
    }

    /// Sets the card kind.
    pub fn card(mut self, card: TwitterCardKind) -> Self {
        self.card = card;
        self
    }

    /// Sets `twitter:site`.
    pub fn site(mut self, site: impl Into<String>) -> Self {
        self.site = Some(site.into());
        self
    }

    /// Sets `twitter:site:id`.
    pub fn site_id(mut self, site_id: impl Into<String>) -> Self {
        self.site_id = Some(site_id.into());
        self
    }

    /// Sets `twitter:creator`.
    pub fn creator(mut self, creator: impl Into<String>) -> Self {
        self.creator = Some(creator.into());
        self
    }

    /// Sets `twitter:creator:id`.
    pub fn creator_id(mut self, creator_id: impl Into<String>) -> Self {
        self.creator_id = Some(creator_id.into());
        self
    }

    /// Sets `twitter:title`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets `twitter:description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets `twitter:image`.
    pub fn image(mut self, image: impl Into<String>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Sets `twitter:image:alt`.
    pub fn image_alt(mut self, alt: impl Into<String>) -> Self {
        self.image_alt = Some(alt.into());
        self
    }

    /// Appends a label/data pair.
    pub fn label(mut self, label: impl Into<String>, data: impl Into<String>) -> Self {
        self.labels.push((label.into(), data.into()));
        self
    }
}

/// The Twitter card-specific meta tags after `twitter:card`.
pub(crate) fn card_extra_tags(card: &TwitterCardKind) -> Vec<(String, String)> {
    let mut tags = Vec::new();
    match card {
        TwitterCardKind::Summary | TwitterCardKind::SummaryLargeImage => {}
        TwitterCardKind::Player(player) => {
            tags.push(("twitter:player".to_owned(), player.url.clone()));
            tags.push(("twitter:player:width".to_owned(), player.width.to_string()));
            tags.push((
                "twitter:player:height".to_owned(),
                player.height.to_string(),
            ));
            if let Some(stream) = &player.stream {
                tags.push(("twitter:player:stream".to_owned(), stream.clone()));
            }
            if let Some(content_type) = &player.stream_content_type {
                tags.push((
                    "twitter:player:stream:content_type".to_owned(),
                    content_type.clone(),
                ));
            }
        }
        TwitterCardKind::App(app) => {
            if let Some(country) = &app.country {
                tags.push(("twitter:app:country".to_owned(), country.clone()));
            }
            for (platform, target) in [
                ("iphone", &app.iphone),
                ("ipad", &app.ipad),
                ("googleplay", &app.googleplay),
            ] {
                if let Some(target) = target {
                    if let Some(name) = &target.name {
                        tags.push((format!("twitter:app:name:{platform}"), name.clone()));
                    }
                    tags.push((format!("twitter:app:id:{platform}"), target.id.clone()));
                    if let Some(url) = &target.url {
                        tags.push((format!("twitter:app:url:{platform}"), url.clone()));
                    }
                }
            }
        }
    }
    tags
}
