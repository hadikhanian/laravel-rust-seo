//! Events, job postings, courses, learning resources, and quizzes.

use super::{Node, custom_schema_enum, schema_enum, schema_object};

custom_schema_enum! {
    /// The concrete type of an [`Event`].
    EventKind {
        /// `Event`.
        Event => "Event",
        /// `MusicEvent`.
        MusicEvent => "MusicEvent",
        /// `BusinessEvent`.
        BusinessEvent => "BusinessEvent",
        /// `SportsEvent`.
        SportsEvent => "SportsEvent",
        /// `EducationEvent`.
        EducationEvent => "EducationEvent",
        /// `ExhibitionEvent`.
        ExhibitionEvent => "ExhibitionEvent",
        /// `Festival`.
        Festival => "Festival",
        /// `SaleEvent`.
        SaleEvent => "SaleEvent",
        /// `SocialEvent`.
        SocialEvent => "SocialEvent",
        /// `TheaterEvent`.
        TheaterEvent => "TheaterEvent",
        /// `DeliveryEvent`.
        DeliveryEvent => "DeliveryEvent",
    }
}

schema_enum! {
    /// How attendees attend an [`Event`].
    EventAttendanceMode {
        /// `OfflineEventAttendanceMode`.
        Offline => "OfflineEventAttendanceMode",
        /// `OnlineEventAttendanceMode`.
        Online => "OnlineEventAttendanceMode",
        /// `MixedEventAttendanceMode`.
        Mixed => "MixedEventAttendanceMode",
    }
}

schema_enum! {
    /// The lifecycle status of an [`Event`].
    EventStatus {
        /// `EventScheduled`.
        Scheduled => "EventScheduled",
        /// `EventCancelled`.
        Cancelled => "EventCancelled",
        /// `EventMovedOnline`.
        MovedOnline => "EventMovedOnline",
        /// `EventPostponed`.
        Postponed => "EventPostponed",
        /// `EventRescheduled`.
        Rescheduled => "EventRescheduled",
    }
}

schema_object! {
    /// An online event location (`VirtualLocation`).
    VirtualLocation => "VirtualLocation",
    fields {
        url => "url",
        name => "name",
        description => "description",
    }
}

schema_object! {
    /// An event performer (`Performer`, typed as `PerformingGroup`).
    Performer => "PerformingGroup",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        same_as => "sameAs",
    }
}

schema_object! {
    /// An event organizer (`Organizer`, typed as `Organization`).
    Organizer => "Organization",
    fields {
        name => "name",
        description => "description",
        url => "url",
        logo => "logo",
        email => "email",
        telephone => "telephone",
        same_as => "sameAs",
        address => "address",
    }
}

schema_object! {
    /// An event (`Event` and its concrete subtypes).
    Event => "Event",
    fields {
        name => "name",
        description => "description",
        start_date => "startDate",
        end_date => "endDate",
        duration => "duration",
        event_attendance_mode => "eventAttendanceMode",
        event_status => "eventStatus",
        location => "location",
        virtual_location => "virtualLocation",
        image => "image",
        organizer => "organizer",
        performer => "performer",
        offers => "offers",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        event_schedule => "eventSchedule",
        is_accessible_for_free => "isAccessibleForFree",
        keywords => "keywords",
        about => "about",
        in_language => "inLanguage",
        maximum_attendee_capacity => "maximumAttendeeCapacity",
        remaining_attendee_capacity => "remainingAttendeeCapacity",
        sponsor => "sponsor",
        super_event => "superEvent",
        sub_event => "subEvent",
        typical_age_range => "typicalAgeRange",
        door_time => "doorTime",
        is_live_broadcast => "isLiveBroadcast",
        event_type => "eventType",
    }
}

impl Event {
    /// Replaces the generic `Event` type with a concrete kind.
    pub fn kind(self, kind: EventKind) -> Self {
        let Self(node) = self;
        Self(node.set_type(kind.as_str()))
    }

    /// Creates an event of the given kind.
    pub fn with_kind(kind: EventKind) -> Self {
        Self::new().kind(kind)
    }

    /// Appends a performer.
    pub fn add_performer(self, performer: impl Into<Node>) -> Self {
        let Self(node) = self;
        let performer: Node = performer.into();
        Self(node.push("performer", performer))
    }

    /// Appends an offer.
    pub fn add_offer(self, offer: impl Into<Node>) -> Self {
        let Self(node) = self;
        let offer: Node = offer.into();
        Self(node.push("offers", offer))
    }

    /// Appends a sub-event.
    pub fn add_sub_event(self, event: impl Into<Node>) -> Self {
        let Self(node) = self;
        let event: Node = event.into();
        Self(node.push("subEvent", event))
    }
}

schema_object! {
    /// A job posting (`JobPosting`).
    JobPosting => "JobPosting",
    fields {
        title => "title",
        description => "description",
        date_posted => "datePosted",
        valid_through => "validThrough",
        employment_type => "employmentType",
        hiring_organization => "hiringOrganization",
        job_location => "jobLocation",
        job_location_type => "jobLocationType",
        applicant_location_requirements => "applicantLocationRequirements",
        base_salary => "baseSalary",
        estimated_salary => "estimatedSalary",
        experience_requirements => "experienceRequirements",
        education_requirements => "educationRequirements",
        qualifications => "qualifications",
        responsibilities => "responsibilities",
        skills => "skills",
        industry => "industry",
        occupational_category => "occupationalCategory",
        direct_apply => "directApply",
        url => "url",
        identifier => "identifier",
        benefits => "benefits",
        work_hours => "workHours",
        incentives => "incentives",
        eligibility_to_work_requirement => "eligibilityToWorkRequirement",
        total_job_openings => "totalJobOpenings",
        in_language => "inLanguage",
        same_as => "sameAs",
    }
}

impl JobPosting {
    /// Marks the job as remote (`jobLocationType: "TELECOMMUTE"`).
    pub fn telecommute(self) -> Self {
        Self(self.0.set("jobLocationType", "TELECOMMUTE"))
    }
}

schema_object! {
    /// A course (`Course`).
    Course => "Course",
    fields {
        name => "name",
        description => "description",
        provider => "provider",
        course_code => "courseCode",
        url => "url",
        image => "image",
        offers => "offers",
        has_course_instance => "hasCourseInstance",
        educational_level => "educationalLevel",
        teaches => "teaches",
        assesses => "assesses",
        competency_required => "competencyRequired",
        course_prerequisites => "coursePrerequisites",
        in_language => "inLanguage",
        about => "about",
        same_as => "sameAs",
        aggregate_rating => "aggregateRating",
        review => "review",
        time_required => "timeRequired",
        syllabus_sections => "syllabusSections",
    }
}

impl Course {
    /// Appends a course instance.
    pub fn instance(self, instance: CourseInstance) -> Self {
        let Self(node) = self;
        Self(node.push("hasCourseInstance", instance))
    }
}

schema_object! {
    /// A concrete course instance (`CourseInstance`).
    CourseInstance => "CourseInstance",
    fields {
        name => "name",
        description => "description",
        course_mode => "courseMode",
        course_schedule => "courseSchedule",
        location => "location",
        instructor => "instructor",
        start_date => "startDate",
        end_date => "endDate",
        url => "url",
        image => "image",
        in_language => "inLanguage",
        offers => "offers",
        course_work_load => "courseWorkload",
    }
}

schema_object! {
    /// A learning resource (`LearningResource`).
    LearningResource => "LearningResource",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        educational_level => "educationalLevel",
        teaches => "teaches",
        assesses => "assesses",
        competency_required => "competencyRequired",
        learning_resource_type => "learningResourceType",
        interactivity_type => "interactivityType",
        is_accessible_for_free => "isAccessibleForFree",
        in_language => "inLanguage",
        educational_alignment => "educationalAlignment",
        about => "about",
        audience => "audience",
        time_required => "timeRequired",
        typical_age_range => "typicalAgeRange",
        license => "license",
    }
}

schema_object! {
    /// A quiz (`Quiz`).
    Quiz => "Quiz",
    fields {
        name => "name",
        description => "description",
        url => "url",
        image => "image",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        educational_level => "educationalLevel",
        teaches => "teaches",
        assesses => "assesses",
        educational_alignment => "educationalAlignment",
        learning_resource_type => "learningResourceType",
        interactivity_type => "interactivityType",
        in_language => "inLanguage",
        about => "about",
        has_part => "hasPart",
        is_part_of => "isPartOf",
        typical_age_range => "typicalAgeRange",
        time_required => "timeRequired",
        is_accessible_for_free => "isAccessibleForFree",
        number_of_questions => "numberOfQuestions",
    }
}
