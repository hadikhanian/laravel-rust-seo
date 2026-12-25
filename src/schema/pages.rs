//! Web page, site, navigation, FAQ, breadcrumb, and medical page schemas.

use super::Node;
use super::schema_object;

schema_object! {
    /// A site search action (`SearchAction`).
    SearchAction => "SearchAction",
    fields {
        target => "target",
        query_input => "query-input",
        name => "name",
        description => "description",
        url => "url",
    }
}

schema_object! {
    /// A question (`Question`).
    Question => "Question",
    fields {
        name => "name",
        text => "text",
        accepted_answer => "acceptedAnswer",
        suggested_answer => "suggestedAnswer",
        answer_count => "answerCount",
        upvote_count => "upvoteCount",
        author => "author",
        date_created => "dateCreated",
        date_modified => "dateModified",
        url => "url",
        edu_question_type => "eduQuestionType",
    }
}

schema_object! {
    /// An answer (`Answer`).
    Answer => "Answer",
    fields {
        text => "text",
        author => "author",
        date_created => "dateCreated",
        date_modified => "dateModified",
        url => "url",
        upvote_count => "upvoteCount",
        comment => "comment",
    }
}

schema_object! {
    /// A breadcrumb or item list entry (`ListItem`).
    ListItem => "ListItem",
    fields {
        position => "position",
        name => "name",
        item => "item",
        url => "url",
        description => "description",
        image => "image",
        next_item => "nextItem",
        previous_item => "previousItem",
    }
}

schema_object! {
    /// A website (`WebSite`), optionally with a `SearchAction`.
    WebSite => "WebSite",
    fields {
        name => "name",
        alternate_name => "alternateName",
        url => "url",
        description => "description",
        in_language => "inLanguage",
        publisher => "publisher",
        potential_action => "potentialAction",
        same_as => "sameAs",
        about => "about",
        keywords => "keywords",
        speakable => "speakable",
        copyright_holder => "copyrightHolder",
        license => "license",
    }
}

schema_object! {
    /// A web page (`WebPage`).
    WebPage => "WebPage",
    fields {
        name => "name",
        headline => "headline",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        date_published => "datePublished",
        date_modified => "dateModified",
        breadcrumb => "breadcrumb",
        potential_action => "potentialAction",
        about => "about",
        main_entity => "mainEntity",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
        keywords => "keywords",
        significant_link => "significantLink",
    }
}

schema_object! {
    /// An about page (`AboutPage`).
    AboutPage => "AboutPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A contact page (`ContactPage`).
    ContactPage => "ContactPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A collection page (`CollectionPage`).
    CollectionPage => "CollectionPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        has_part => "hasPart",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A search results page (`SearchResultsPage`).
    SearchResultsPage => "SearchResultsPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A profile page (`ProfilePage`).
    ProfilePage => "ProfilePage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// An item detail page (`ItemPage`).
    ItemPage => "ItemPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A checkout page (`CheckoutPage`).
    CheckoutPage => "CheckoutPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        has_part => "hasPart",
        potential_action => "potentialAction",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A frequently asked questions page (`FAQPage`).
    FAQPage => "FAQPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A question-and-answer page (`QAPage`).
    QAPage => "QAPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A breadcrumb trail (`BreadcrumbList`).
    BreadcrumbList => "BreadcrumbList",
    fields {
        name => "name",
        description => "description",
        url => "url",
        item_list_element => "itemListElement",
        number_of_items => "numberOfItems",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A list of items (`ItemList`).
    ItemList => "ItemList",
    fields {
        name => "name",
        description => "description",
        url => "url",
        item_list_element => "itemListElement",
        item_list_order => "itemListOrder",
        number_of_items => "numberOfItems",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A site navigation element (`SiteNavigationElement`).
    SiteNavigationElement => "SiteNavigationElement",
    fields {
        name => "name",
        url => "url",
        description => "description",
        image => "image",
        has_part => "hasPart",
        is_part_of => "isPartOf",
        position => "position",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A special announcement (`SpecialAnnouncement`).
    SpecialAnnouncement => "SpecialAnnouncement",
    fields {
        name => "name",
        text => "text",
        category => "category",
        date_posted => "datePosted",
        expires => "expires",
        announcement_location => "announcementLocation",
        description => "description",
        url => "url",
        image => "image",
        publisher => "publisher",
        author => "author",
        date_published => "datePublished",
        date_modified => "dateModified",
        disease_spread_statistics => "diseaseSpreadStatistics",
        get_test_url => "getTestUrl",
        news_updates_and_guidelines => "newsUpdatesAndGuidelines",
        public_transport_closures_info => "publicTransportClosuresInfo",
        quarantine_guidelines => "quarantineGuidelines",
        school_closures_info => "schoolClosuresInfo",
        travel_bans => "travelBans",
        web_feed => "webFeed",
        spatial_coverage => "spatialCoverage",
    }
}

schema_object! {
    /// A medical web page (`MedicalWebPage`).
    MedicalWebPage => "MedicalWebPage",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
        audience => "audience",
        last_reviewed => "lastReviewed",
        reviewed_by => "reviewedBy",
        medical_audience => "medicalAudience",
        specialty => "specialty",
        aspect => "aspect",
    }
}

schema_object! {
    /// Health topic content (`HealthTopicContent`).
    HealthTopicContent => "HealthTopicContent",
    fields {
        name => "name",
        description => "description",
        url => "url",
        in_language => "inLanguage",
        is_part_of => "isPartOf",
        primary_image_of_page => "primaryImageOfPage",
        image => "image",
        main_entity => "mainEntity",
        about => "about",
        breadcrumb => "breadcrumb",
        date_published => "datePublished",
        date_modified => "dateModified",
        publisher => "publisher",
        author => "author",
        speakable => "speakable",
        is_accessible_for_free => "isAccessibleForFree",
        has_part => "hasPart",
        health_condition => "healthCondition",
    }
}

impl WebSite {
    /// Sets the site's `SearchAction` potential action.
    pub fn search_action(self, action: SearchAction) -> Self {
        Self(self.0.set("potentialAction", action))
    }
}

impl Question {
    /// Appends a suggested answer.
    pub fn suggested(self, answer: impl Into<Node>) -> Self {
        let Self(node) = self;
        let answer: Node = answer.into();
        Self(node.push("suggestedAnswer", answer))
    }
}

impl FAQPage {
    /// Appends a question to `mainEntity`.
    pub fn question(self, question: impl Into<Node>) -> Self {
        let Self(node) = self;
        let question: Node = question.into();
        Self(node.push("mainEntity", question))
    }
}

impl QAPage {
    /// Sets the page's main question.
    pub fn question(self, question: Question) -> Self {
        Self(self.0.set("mainEntity", question))
    }
}

impl BreadcrumbList {
    /// Appends a breadcrumb item to `itemListElement`.
    pub fn item(self, item: ListItem) -> Self {
        let Self(node) = self;
        Self(node.push("itemListElement", item))
    }
}

impl ItemList {
    /// Appends an item to `itemListElement`.
    pub fn item(self, item: ListItem) -> Self {
        let Self(node) = self;
        Self(node.push("itemListElement", item))
    }
}
