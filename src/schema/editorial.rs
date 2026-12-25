//! Editorial and user-generated content schemas: articles, posts, reviews,
//! comments, and fact checks.

use super::Node;
use super::schema_object;

schema_object! {
    /// An article (`Article`).
    Article => "Article",
    fields {
        headline => "headline",
        alternative_headline => "alternativeHeadline",
        description => "description",
        article_body => "articleBody",
        article_section => "articleSection",
        keywords => "keywords",
        author => "author",
        editor => "editor",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        thumbnail_url => "thumbnailUrl",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        word_count => "wordCount",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        citation => "citation",
        license => "license",
        copyright_holder => "copyrightHolder",
        encoding_format => "encodingFormat",
    }
}

schema_object! {
    /// A news article (`NewsArticle`).
    NewsArticle => "NewsArticle",
    fields {
        headline => "headline",
        alternative_headline => "alternativeHeadline",
        description => "description",
        article_body => "articleBody",
        article_section => "articleSection",
        keywords => "keywords",
        author => "author",
        editor => "editor",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        word_count => "wordCount",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        dateline => "dateline",
        print_column => "printColumn",
        print_edition => "printEdition",
        print_page => "printPage",
        print_section => "printSection",
    }
}

schema_object! {
    /// A blog post (`BlogPosting`).
    BlogPosting => "BlogPosting",
    fields {
        headline => "headline",
        alternative_headline => "alternativeHeadline",
        description => "description",
        article_body => "articleBody",
        article_section => "articleSection",
        keywords => "keywords",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        word_count => "wordCount",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        blog_id => "blogId",
        license => "license",
    }
}

schema_object! {
    /// A technical article (`TechArticle`).
    TechArticle => "TechArticle",
    fields {
        headline => "headline",
        description => "description",
        article_body => "articleBody",
        article_section => "articleSection",
        keywords => "keywords",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        word_count => "wordCount",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        dependencies => "dependencies",
        proficiencies => "proficiencies",
    }
}

schema_object! {
    /// A scholarly article (`ScholarlyArticle`).
    ScholarlyArticle => "ScholarlyArticle",
    fields {
        headline => "headline",
        description => "description",
        article_body => "articleBody",
        keywords => "keywords",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        citation => "citation",
        same_as => "sameAs",
        is_based_on => "isBasedOn",
        page_start => "pageStart",
        page_end => "pageEnd",
        pagination => "pagination",
        issn => "issn",
    }
}

schema_object! {
    /// A report (`Report`).
    Report => "Report",
    fields {
        headline => "headline",
        description => "description",
        article_body => "articleBody",
        keywords => "keywords",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        about => "about",
        mentions => "mentions",
        report_number => "reportNumber",
        license => "license",
    }
}

schema_object! {
    /// A live blog (`LiveBlogPosting`).
    LiveBlogPosting => "LiveBlogPosting",
    fields {
        headline => "headline",
        description => "description",
        article_body => "articleBody",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
        coverage_start_time => "coverageStartTime",
        coverage_end_time => "coverageEndTime",
        live_blog_update => "liveBlogUpdate",
    }
}

schema_object! {
    /// A forum discussion post (`DiscussionForumPosting`).
    DiscussionForumPosting => "DiscussionForumPosting",
    fields {
        headline => "headline",
        text => "text",
        author => "author",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        image => "image",
        in_language => "inLanguage",
        interaction_statistic => "interactionStatistic",
        shared_content => "sharedContent",
        is_part_of => "isPartOf",
        about => "about",
        comment => "comment",
        publisher => "publisher",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
    }
}

schema_object! {
    /// A social media post (`SocialMediaPosting`).
    SocialMediaPosting => "SocialMediaPosting",
    fields {
        headline => "headline",
        article_body => "articleBody",
        author => "author",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        image => "image",
        in_language => "inLanguage",
        interaction_statistic => "interactionStatistic",
        shared_content => "sharedContent",
        comment => "comment",
        publisher => "publisher",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
    }
}

schema_object! {
    /// A review (`Review`).
    Review => "Review",
    fields {
        name => "name",
        item_reviewed => "itemReviewed",
        review_body => "reviewBody",
        review_rating => "reviewRating",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        in_language => "inLanguage",
        review_aspect => "reviewAspect",
        positive_notes => "positiveNotes",
        negative_notes => "negativeNotes",
        image => "image",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A critic review (`CriticReview`).
    CriticReview => "CriticReview",
    fields {
        name => "name",
        item_reviewed => "itemReviewed",
        review_body => "reviewBody",
        review_rating => "reviewRating",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        in_language => "inLanguage",
        review_aspect => "reviewAspect",
        positive_notes => "positiveNotes",
        negative_notes => "negativeNotes",
        image => "image",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A comment (`Comment`).
    Comment => "Comment",
    fields {
        name => "name",
        text => "text",
        author => "author",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        upvote_count => "upvoteCount",
        downvote_count => "downvoteCount",
        parent_item => "parentItem",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A fact-check article (`ClaimReview`).
    ClaimReview => "ClaimReview",
    fields {
        name => "name",
        alternate_name => "alternateName",
        item_reviewed => "itemReviewed",
        claim_reviewed => "claimReviewed",
        review_body => "reviewBody",
        review_rating => "reviewRating",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        in_language => "inLanguage",
        image => "image",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

impl SocialMediaPosting {
    /// Appends a comment to `comment`.
    pub fn comment_item(self, comment: impl Into<Node>) -> Self {
        let Self(node) = self;
        let comment: Node = comment.into();
        Self(node.push("comment", comment))
    }
}

impl DiscussionForumPosting {
    /// Appends a comment to `comment`.
    pub fn comment_item(self, comment: impl Into<Node>) -> Self {
        let Self(node) = self;
        let comment: Node = comment.into();
        Self(node.push("comment", comment))
    }
}

impl LiveBlogPosting {
    /// Appends an update to `liveBlogUpdate`.
    pub fn update(self, update: impl Into<Node>) -> Self {
        let Self(node) = self;
        let update: Node = update.into();
        Self(node.push("liveBlogUpdate", update))
    }
}

impl Article {
    /// Appends a tag to `keywords` when called repeatedly.
    pub fn tag(self, keyword: impl Into<String>) -> Self {
        let Self(node) = self;
        let keyword: String = keyword.into();
        Self(node.push("keywords", keyword))
    }
}
