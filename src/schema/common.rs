//! Shared structured values: addresses, coordinates, images, ratings,
//! quantities, speakable specs, and entity-grounding terms.

use super::Node;
use super::schema_object;

schema_object! {
    /// A postal address (`PostalAddress`).
    PostalAddress => "PostalAddress",
    fields {
        street_address => "streetAddress",
        address_locality => "addressLocality",
        address_region => "addressRegion",
        postal_code => "postalCode",
        address_country => "addressCountry",
        post_office_box_number => "postOfficeBoxNumber",
    }
}

schema_object! {
    /// Geographic coordinates (`GeoCoordinates`).
    GeoCoordinates => "GeoCoordinates",
    fields {
        latitude => "latitude",
        longitude => "longitude",
        elevation => "elevation",
        address => "address",
    }
}

schema_object! {
    /// Opening hours (`OpeningHoursSpecification`).
    OpeningHoursSpecification => "OpeningHoursSpecification",
    fields {
        day_of_week => "dayOfWeek",
        opens => "opens",
        closes => "closes",
        valid_from => "validFrom",
        valid_through => "validThrough",
    }
}

schema_object! {
    /// A contact point (`ContactPoint`).
    ContactPoint => "ContactPoint",
    fields {
        telephone => "telephone",
        contact_type => "contactType",
        email => "email",
        area_served => "areaServed",
        available_language => "availableLanguage",
        contact_option => "contactOption",
        hours_available => "hoursAvailable",
        url => "url",
    }
}

schema_object! {
    /// An image with licensing metadata (`ImageObject`).
    ImageObject => "ImageObject",
    fields {
        url => "url",
        width => "width",
        height => "height",
        caption => "caption",
        credit_text => "creditText",
        copyright_notice => "copyrightNotice",
        license => "license",
        acquire_license_page => "acquireLicensePage",
        content_url => "contentUrl",
        thumbnail_url => "thumbnailUrl",
        encoding_format => "encodingFormat",
        upload_date => "uploadDate",
        creator => "creator",
    }
}

schema_object! {
    /// A monetary amount (`MonetaryAmount`).
    MonetaryAmount => "MonetaryAmount",
    fields {
        currency => "currency",
        value => "value",
        min_value => "minValue",
        max_value => "maxValue",
        unit_text => "unitText",
    }
}

schema_object! {
    /// A numeric quantity (`QuantitativeValue`).
    QuantitativeValue => "QuantitativeValue",
    fields {
        value => "value",
        min_value => "minValue",
        max_value => "maxValue",
        unit_code => "unitCode",
        unit_text => "unitText",
    }
}

schema_object! {
    /// A rating summary (`AggregateRating` and rating values).
    AggregateRating => "AggregateRating",
    fields {
        rating_value => "ratingValue",
        best_rating => "bestRating",
        worst_rating => "worstRating",
        rating_count => "ratingCount",
        review_count => "reviewCount",
        item_reviewed => "itemReviewed",
    }
}

schema_object! {
    /// An interaction counter (`InteractionCounter`).
    InteractionCounter => "InteractionCounter",
    fields {
        interaction_type => "interactionType",
        user_interaction_count => "userInteractionCount",
        watch_count => "watchCount",
        like_count => "likeCount",
        comment_count => "commentCount",
        share_count => "shareCount",
        subscribe_count => "subscribeCount",
    }
}

schema_object! {
    /// Selectors for text-to-speech and voice assistants (`SpeakableSpecification`).
    SpeakableSpecification => "SpeakableSpecification",
    fields {
        css_selector => "cssSelector",
        xpath => "xpath",
    }
}

schema_object! {
    /// A glossary term (`DefinedTerm`).
    DefinedTerm => "DefinedTerm",
    fields {
        name => "name",
        term_code => "termCode",
        description => "description",
        in_defined_term_set => "inDefinedTermSet",
        url => "url",
        same_as => "sameAs",
    }
}

schema_object! {
    /// A glossary or entity taxonomy (`DefinedTermSet`).
    DefinedTermSet => "DefinedTermSet",
    fields {
        name => "name",
        description => "description",
        url => "url",
        has_defined_term => "hasDefinedTerm",
        in_language => "inLanguage",
        same_as => "sameAs",
    }
}

impl DefinedTermSet {
    /// Appends a term to `hasDefinedTerm`.
    pub fn term(self, term: impl Into<Node>) -> Self {
        let Self(node) = self;
        let term: Node = term.into();
        Self(node.push("hasDefinedTerm", term))
    }
}

impl SpeakableSpecification {
    /// Appends a CSS selector to `cssSelector`.
    pub fn selector(self, selector: impl Into<String>) -> Self {
        let Self(node) = self;
        let selector: String = selector.into();
        Self(node.push("cssSelector", selector))
    }

    /// Appends an XPath expression to `xpath`.
    pub fn xpath_expr(self, xpath: impl Into<String>) -> Self {
        let Self(node) = self;
        let xpath: String = xpath.into();
        Self(node.push("xpath", xpath))
    }
}
