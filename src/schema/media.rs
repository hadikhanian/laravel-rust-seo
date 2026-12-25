//! Media, publishing, software, games, datasets, and creative works.

use super::schema_object;

schema_object! {
    /// A video (`VideoObject`).
    VideoObject => "VideoObject",
    fields {
        name => "name",
        description => "description",
        thumbnail_url => "thumbnailUrl",
        upload_date => "uploadDate",
        duration => "duration",
        content_url => "contentUrl",
        embed_url => "embedUrl",
        expires => "expires",
        regions_allowed => "regionsAllowed",
        interaction_statistic => "interactionStatistic",
        creator => "creator",
        publisher => "publisher",
        transcript => "transcript",
        caption => "caption",
        has_part => "hasPart",
        potential_action => "potentialAction",
        publication => "publication",
        broadcast_of_event => "broadcastOfEvent",
        is_family_friendly => "isFamilyFriendly",
        genre => "genre",
        keywords => "keywords",
        in_language => "inLanguage",
        width => "width",
        height => "height",
        encoding_format => "encodingFormat",
        video_quality => "videoQuality",
        content_size => "contentSize",
        date_published => "datePublished",
        date_modified => "dateModified",
        url => "url",
        aggregate_rating => "aggregateRating",
        review => "review",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A clip within a video (`Clip`).
    Clip => "Clip",
    fields {
        name => "name",
        start_offset => "startOffset",
        end_offset => "endOffset",
        url => "url",
        thumbnail_url => "thumbnailUrl",
        description => "description",
        part_of_series => "partOfSeries",
        clip_number => "clipNumber",
        actor => "actor",
        director => "director",
        music_by => "musicBy",
        duration => "duration",
        date_published => "datePublished",
        date_modified => "dateModified",
        image => "image",
        keywords => "keywords",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A live or scheduled broadcast (`BroadcastEvent`).
    BroadcastEvent => "BroadcastEvent",
    fields {
        name => "name",
        description => "description",
        start_date => "startDate",
        end_date => "endDate",
        is_live_broadcast => "isLiveBroadcast",
        video_format => "videoFormat",
        url => "url",
        broadcast_of_event => "broadcastOfEvent",
        published_on => "publishedOn",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A seek-to action for video key moments (`SeekToAction`).
    SeekToAction => "SeekToAction",
    fields {
        target => "target",
        start_offset_input => "startOffset-input",
        name => "name",
        description => "description",
        url => "url",
    }
}

schema_object! {
    /// An audio file (`AudioObject`).
    AudioObject => "AudioObject",
    fields {
        name => "name",
        description => "description",
        content_url => "contentUrl",
        embed_url => "embedUrl",
        duration => "duration",
        upload_date => "uploadDate",
        encoding_format => "encodingFormat",
        thumbnail_url => "thumbnailUrl",
        creator => "creator",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        in_language => "inLanguage",
        transcript => "transcript",
        regions_allowed => "regionsAllowed",
        is_family_friendly => "isFamilyFriendly",
        genre => "genre",
        keywords => "keywords",
        interaction_statistic => "interactionStatistic",
        url => "url",
    }
}

schema_object! {
    /// A podcast series (`PodcastSeries`).
    PodcastSeries => "PodcastSeries",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        publisher => "publisher",
        web_feed => "webFeed",
        in_language => "inLanguage",
        same_as => "sameAs",
        date_published => "datePublished",
        date_modified => "dateModified",
        keywords => "keywords",
        about => "about",
        aggregate_rating => "aggregateRating",
        review => "review",
        copyright_holder => "copyrightHolder",
        license => "license",
        genre => "genre",
        is_family_friendly => "isFamilyFriendly",
        number_of_episodes => "numberOfEpisodes",
        start_date => "startDate",
        end_date => "endDate",
    }
}

schema_object! {
    /// A podcast episode (`PodcastEpisode`).
    PodcastEpisode => "PodcastEpisode",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        part_of_series => "partOfSeries",
        episode_number => "episodeNumber",
        season_number => "seasonNumber",
        duration => "duration",
        date_published => "datePublished",
        date_modified => "dateModified",
        associated_media => "associatedMedia",
        transcript => "transcript",
        author => "author",
        publisher => "publisher",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        interaction_statistic => "interactionStatistic",
        aggregate_rating => "aggregateRating",
        review => "review",
    }
}

schema_object! {
    /// A music recording (`MusicRecording`).
    MusicRecording => "MusicRecording",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        by_artist => "byArtist",
        duration => "duration",
        in_album => "inAlbum",
        date_published => "datePublished",
        date_modified => "dateModified",
        isrc_code => "isrcCode",
        recording_of => "recordingOf",
        genre => "genre",
        keywords => "keywords",
        in_language => "inLanguage",
        publisher => "publisher",
        author => "author",
        aggregate_rating => "aggregateRating",
        review => "review",
        audio => "audio",
    }
}

schema_object! {
    /// A music album (`MusicAlbum`).
    MusicAlbum => "MusicAlbum",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        by_artist => "byArtist",
        album_production_type => "albumProductionType",
        album_release_type => "albumReleaseType",
        album_release => "albumRelease",
        num_tracks => "numTracks",
        track => "track",
        date_published => "datePublished",
        date_modified => "dateModified",
        genre => "genre",
        keywords => "keywords",
        in_language => "inLanguage",
        publisher => "publisher",
        author => "author",
        aggregate_rating => "aggregateRating",
        review => "review",
        catalog_number => "catalogNumber",
        record_label => "recordLabel",
    }
}

schema_object! {
    /// A music group or band (`MusicGroup`).
    MusicGroup => "MusicGroup",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        genre => "genre",
        member => "member",
        founding_location => "foundingLocation",
        founding_date => "foundingDate",
        dissolved_date => "dissolvedDate",
        same_as => "sameAs",
        logo => "logo",
        email => "email",
        telephone => "telephone",
        address => "address",
        album => "album",
        track => "track",
        event => "event",
    }
}

schema_object! {
    /// A book (`Book`).
    Book => "Book",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        editor => "editor",
        illustrator => "illustrator",
        translator => "translator",
        publisher => "publisher",
        isbn => "isbn",
        number_of_pages => "numberOfPages",
        book_edition => "bookEdition",
        book_format => "bookFormat",
        date_published => "datePublished",
        date_modified => "dateModified",
        in_language => "inLanguage",
        genre => "genre",
        keywords => "keywords",
        about => "about",
        aggregate_rating => "aggregateRating",
        review => "review",
        same_as => "sameAs",
        has_part => "hasPart",
        work_example => "workExample",
        license => "license",
    }
}

schema_object! {
    /// A movie (`Movie`).
    Movie => "Movie",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        director => "director",
        actor => "actor",
        producer => "producer",
        production_company => "productionCompany",
        duration => "duration",
        date_published => "datePublished",
        date_modified => "dateModified",
        content_rating => "contentRating",
        genre => "genre",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        aggregate_rating => "aggregateRating",
        review => "review",
        trailer => "trailer",
        subtitle_language => "subtitleLanguage",
        spoken_language => "spokenLanguage",
        country_of_origin => "countryOfOrigin",
        same_as => "sameAs",
        potential_action => "potentialAction",
    }
}

schema_object! {
    /// A TV series (`TVSeries`).
    TVSeries => "TVSeries",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        actor => "actor",
        director => "director",
        creator => "creator",
        number_of_seasons => "numberOfSeasons",
        number_of_episodes => "numberOfEpisodes",
        start_date => "startDate",
        end_date => "endDate",
        genre => "genre",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        aggregate_rating => "aggregateRating",
        review => "review",
        trailer => "trailer",
        country_of_origin => "countryOfOrigin",
        production_company => "productionCompany",
        same_as => "sameAs",
        potential_action => "potentialAction",
    }
}

schema_object! {
    /// A TV episode (`TVEpisode`).
    TVEpisode => "TVEpisode",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        part_of_series => "partOfSeries",
        part_of_season => "partOfSeason",
        episode_number => "episodeNumber",
        season_number => "seasonNumber",
        actor => "actor",
        director => "director",
        duration => "duration",
        date_published => "datePublished",
        date_modified => "dateModified",
        genre => "genre",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        aggregate_rating => "aggregateRating",
        review => "review",
        trailer => "trailer",
    }
}

schema_object! {
    /// A software application (`SoftwareApplication`).
    SoftwareApplication => "SoftwareApplication",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        application_category => "applicationCategory",
        application_sub_category => "applicationSubCategory",
        operating_system => "operatingSystem",
        software_version => "softwareVersion",
        software_requirements => "softwareRequirements",
        file_size => "fileSize",
        install_url => "installUrl",
        download_url => "downloadUrl",
        release_notes => "releaseNotes",
        date_published => "datePublished",
        date_modified => "dateModified",
        author => "author",
        publisher => "publisher",
        offers => "offers",
        aggregate_rating => "aggregateRating",
        review => "review",
        feature_list => "featureList",
        screenshot => "screenshot",
        permissions => "permissions",
        storage_requirements => "storageRequirements",
        memory_requirements => "memoryRequirements",
        processor_requirements => "processorRequirements",
        available_on_device => "availableOnDevice",
        countries_supported => "countriesSupported",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        license => "license",
        same_as => "sameAs",
        content_rating => "contentRating",
    }
}

schema_object! {
    /// A mobile application (`MobileApplication`).
    MobileApplication => "MobileApplication",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        application_category => "applicationCategory",
        operating_system => "operatingSystem",
        software_version => "softwareVersion",
        offers => "offers",
        aggregate_rating => "aggregateRating",
        review => "review",
        author => "author",
        publisher => "publisher",
        install_url => "installUrl",
        date_published => "datePublished",
        date_modified => "dateModified",
        feature_list => "featureList",
        screenshot => "screenshot",
        content_rating => "contentRating",
        countries_supported => "countriesSupported",
        in_language => "inLanguage",
        is_accessible_for_free => "isAccessibleForFree",
        license => "license",
        same_as => "sameAs",
    }
}

schema_object! {
    /// A web application (`WebApplication`).
    WebApplication => "WebApplication",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        application_category => "applicationCategory",
        browser_requirements => "browserRequirements",
        operating_system => "operatingSystem",
        software_version => "softwareVersion",
        offers => "offers",
        aggregate_rating => "aggregateRating",
        review => "review",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        feature_list => "featureList",
        screenshot => "screenshot",
        permissions => "permissions",
        is_accessible_for_free => "isAccessibleForFree",
        in_language => "inLanguage",
        same_as => "sameAs",
    }
}

schema_object! {
    /// A video game (`VideoGame`).
    VideoGame => "VideoGame",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        game_platform => "gamePlatform",
        play_mode => "playMode",
        genre => "genre",
        publisher => "publisher",
        author => "author",
        date_published => "datePublished",
        date_modified => "dateModified",
        offers => "offers",
        aggregate_rating => "aggregateRating",
        review => "review",
        game_item => "gameItem",
        character_attribute => "characterAttribute",
        cheat_code => "cheatCode",
        number_of_players => "numberOfPlayers",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        same_as => "sameAs",
        content_rating => "contentRating",
    }
}

schema_object! {
    /// A dataset (`Dataset`).
    Dataset => "Dataset",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        creator => "creator",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        license => "license",
        keywords => "keywords",
        temporal_coverage => "temporalCoverage",
        spatial_coverage => "spatialCoverage",
        variable_measured => "variableMeasured",
        measurement_technique => "measurementTechnique",
        distribution => "distribution",
        included_in_data_catalog => "includedInDataCatalog",
        is_accessible_for_free => "isAccessibleForFree",
        in_language => "inLanguage",
        same_as => "sameAs",
        citation => "citation",
        about => "about",
        version => "version",
        identifier => "identifier",
    }
}

schema_object! {
    /// A creative work (`CreativeWork`).
    CreativeWork => "CreativeWork",
    fields {
        name => "name",
        headline => "headline",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        creator => "creator",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        date_created => "dateCreated",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        mentions => "mentions",
        license => "license",
        copyright_holder => "copyrightHolder",
        copyright_year => "copyrightYear",
        is_accessible_for_free => "isAccessibleForFree",
        aggregate_rating => "aggregateRating",
        review => "review",
        same_as => "sameAs",
        genre => "genre",
        text => "text",
        thumbnail_url => "thumbnailUrl",
        encoding => "encoding",
        interaction_statistic => "interactionStatistic",
        potential_action => "potentialAction",
        speakable => "speakable",
        main_entity_of_page => "mainEntityOfPage",
    }
}

schema_object! {
    /// A digital document (`DigitalDocument`).
    DigitalDocument => "DigitalDocument",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        in_language => "inLanguage",
        keywords => "keywords",
        about => "about",
        encoding_format => "encodingFormat",
        number_of_pages => "numberOfPages",
        text => "text",
        license => "license",
        is_accessible_for_free => "isAccessibleForFree",
        same_as => "sameAs",
        potential_action => "potentialAction",
        has_part => "hasPart",
    }
}

impl VideoObject {
    /// Appends a clip to `hasPart`.
    pub fn clip(self, clip: Clip) -> Self {
        let Self(node) = self;
        Self(node.push("hasPart", clip))
    }

    /// Appends an interaction counter.
    pub fn interaction(self, counter: super::InteractionCounter) -> Self {
        let Self(node) = self;
        Self(node.push("interactionStatistic", counter))
    }

    /// Sets the seek-to potential action.
    pub fn seek_action(self, action: SeekToAction) -> Self {
        Self(self.0.set("potentialAction", action))
    }
}

impl PodcastSeries {
    /// Appends an episode to `hasPart`.
    pub fn episode(self, episode: PodcastEpisode) -> Self {
        let Self(node) = self;
        Self(node.push("hasPart", episode))
    }
}

impl MusicAlbum {
    /// Appends a track to `track`.
    pub fn add_track(self, track: impl Into<super::Node>) -> Self {
        let Self(node) = self;
        let track: super::Node = track.into();
        Self(node.push("track", track))
    }
}

impl MusicGroup {
    /// Appends a member to `member`.
    pub fn add_member(self, member: impl Into<super::Node>) -> Self {
        let Self(node) = self;
        let member: super::Node = member.into();
        Self(node.push("member", member))
    }
}

impl TVSeries {
    /// Appends an actor to `actor`.
    pub fn add_actor(self, actor: impl Into<super::Node>) -> Self {
        let Self(node) = self;
        let actor: super::Node = actor.into();
        Self(node.push("actor", actor))
    }
}
