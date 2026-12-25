//! Organizations, local businesses, places, and people.

use super::{custom_schema_enum, schema_object};

custom_schema_enum! {
    /// The concrete type of a [`LocalBusiness`].
    LocalBusinessKind {
        /// `Store`.
        Store => "Store",
        /// `Restaurant`.
        Restaurant => "Restaurant",
        /// `Bakery`.
        Bakery => "Bakery",
        /// `CafeOrCoffeeShop`.
        CafeOrCoffeeShop => "CafeOrCoffeeShop",
        /// `Hotel`.
        Hotel => "Hotel",
        /// `MedicalClinic`.
        MedicalClinic => "MedicalClinic",
        /// `Dentist`.
        Dentist => "Dentist",
        /// `Pharmacy`.
        Pharmacy => "Pharmacy",
        /// `AutoDealer`.
        AutoDealer => "AutoDealer",
        /// `RealEstateAgent`.
        RealEstateAgent => "RealEstateAgent",
        /// `LegalService`.
        LegalService => "LegalService",
        /// `FinancialService`.
        FinancialService => "FinancialService",
        /// `HealthAndBeautyBusiness`.
        HealthAndBeautyBusiness => "HealthAndBeautyBusiness",
        /// `HomeAndConstructionBusiness`.
        HomeAndConstructionBusiness => "HomeAndConstructionBusiness",
        /// `SportsActivityLocation`.
        SportsActivityLocation => "SportsActivityLocation",
    }
}

schema_object! {
    /// An organization (`Organization`).
    Organization => "Organization",
    fields {
        name => "name",
        legal_name => "legalName",
        url => "url",
        logo => "logo",
        image => "image",
        description => "description",
        same_as => "sameAs",
        address => "address",
        contact_point => "contactPoint",
        email => "email",
        telephone => "telephone",
        founder => "founder",
        founding_date => "foundingDate",
        founding_location => "foundingLocation",
        number_of_employees => "numberOfEmployees",
        tax_id => "taxID",
        vat_id => "vatID",
        iso6523_code => "iso6523Code",
        department => "department",
        parent_organization => "parentOrganization",
        brand => "brand",
        slogan => "slogan",
        award => "award",
        knows_about => "knowsAbout",
        alumni => "alumni",
        location => "location",
        has_offer_catalog => "hasOfferCatalog",
        aggregate_rating => "aggregateRating",
        review => "review",
        area_served => "areaServed",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A corporation (`Corporation`).
    Corporation => "Corporation",
    fields {
        name => "name",
        legal_name => "legalName",
        url => "url",
        logo => "logo",
        image => "image",
        description => "description",
        same_as => "sameAs",
        address => "address",
        contact_point => "contactPoint",
        telephone => "telephone",
        email => "email",
        founder => "founder",
        founding_date => "foundingDate",
        number_of_employees => "numberOfEmployees",
        ticker_symbol => "tickerSymbol",
        brand => "brand",
        parent_organization => "parentOrganization",
        slogan => "slogan",
        award => "award",
        knows_about => "knowsAbout",
        aggregate_rating => "aggregateRating",
        review => "review",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A local business (`LocalBusiness` and its concrete subtypes).
    LocalBusiness => "LocalBusiness",
    fields {
        name => "name",
        legal_name => "legalName",
        description => "description",
        url => "url",
        image => "image",
        logo => "logo",
        telephone => "telephone",
        email => "email",
        address => "address",
        geo => "geo",
        opening_hours_specification => "openingHoursSpecification",
        opening_hours => "openingHours",
        price_range => "priceRange",
        currencies_accepted => "currenciesAccepted",
        payment_accepted => "paymentAccepted",
        area_served => "areaServed",
        has_map => "hasMap",
        same_as => "sameAs",
        aggregate_rating => "aggregateRating",
        review => "review",
        makes_offer => "makesOffer",
        founder => "founder",
        founding_date => "foundingDate",
        parent_organization => "parentOrganization",
        department => "department",
        brand => "brand",
        slogan => "slogan",
        knows_about => "knowsAbout",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// A place (`Place`).
    Place => "Place",
    fields {
        name => "name",
        description => "description",
        address => "address",
        geo => "geo",
        latitude => "latitude",
        longitude => "longitude",
        contained_in_place => "containedInPlace",
        url => "url",
        image => "image",
        opening_hours_specification => "openingHoursSpecification",
        same_as => "sameAs",
        telephone => "telephone",
        has_map => "hasMap",
        area_served => "areaServed",
        amenity_feature => "amenityFeature",
        public_access => "publicAccess",
        is_accessible_for_free => "isAccessibleForFree",
    }
}

schema_object! {
    /// A person (`Person`).
    Person => "Person",
    fields {
        name => "name",
        given_name => "givenName",
        family_name => "familyName",
        alternate_name => "alternateName",
        url => "url",
        image => "image",
        job_title => "jobTitle",
        works_for => "worksFor",
        affiliation => "affiliation",
        alumni_of => "alumniOf",
        same_as => "sameAs",
        email => "email",
        telephone => "telephone",
        address => "address",
        birth_date => "birthDate",
        gender => "gender",
        nationality => "nationality",
        knows_about => "knowsAbout",
        description => "description",
        award => "award",
        honorific_prefix => "honorificPrefix",
        honorific_suffix => "honorificSuffix",
        has_credential => "hasCredential",
        main_entity_of_page => "mainEntityOfPage",
        in_language => "inLanguage",
    }
}

impl LocalBusiness {
    /// Replaces the generic `LocalBusiness` type with a concrete kind.
    pub fn kind(self, kind: LocalBusinessKind) -> Self {
        let Self(node) = self;
        Self(node.set_type(kind.as_str()))
    }

    /// Creates a local business of the given kind.
    pub fn with_kind(kind: LocalBusinessKind) -> Self {
        Self::new().kind(kind)
    }

    /// Appends an opening-hours specification.
    pub fn hours(self, hours: super::OpeningHoursSpecification) -> Self {
        let Self(node) = self;
        Self(node.push("openingHoursSpecification", hours))
    }
}

impl Organization {
    /// Appends a `sameAs` URL.
    pub fn same(self, url: impl Into<String>) -> Self {
        let Self(node) = self;
        let url: String = url.into();
        Self(node.push("sameAs", url))
    }

    /// Appends a contact point.
    pub fn contact(self, contact: super::ContactPoint) -> Self {
        let Self(node) = self;
        Self(node.push("contactPoint", contact))
    }
}

impl Corporation {
    /// Appends a `sameAs` URL.
    pub fn same(self, url: impl Into<String>) -> Self {
        let Self(node) = self;
        let url: String = url.into();
        Self(node.push("sameAs", url))
    }
}

impl Person {
    /// Appends a `sameAs` URL.
    pub fn same(self, url: impl Into<String>) -> Self {
        let Self(node) = self;
        let url: String = url.into();
        Self(node.push("sameAs", url))
    }
}
