//! Commerce schemas: products, offers, shipping, returns, brands, units, and
//! services.

use super::Node;
use super::schema_object;

schema_object! {
    /// A product (`Product`).
    Product => "Product",
    fields {
        name => "name",
        description => "description",
        sku => "sku",
        gtin8 => "gtin8",
        gtin12 => "gtin12",
        gtin13 => "gtin13",
        gtin14 => "gtin14",
        mpn => "mpn",
        brand => "brand",
        image => "image",
        offers => "offers",
        aggregate_offer => "offers",
        review => "review",
        aggregate_rating => "aggregateRating",
        category => "category",
        url => "url",
        material => "material",
        color => "color",
        weight => "weight",
        width => "width",
        height => "height",
        depth => "depth",
        audience => "audience",
        is_related_to => "isRelatedTo",
        is_similar_to => "isSimilarTo",
        has_variant => "hasVariant",
        in_language => "inLanguage",
        main_entity_of_page => "mainEntityOfPage",
    }
}

schema_object! {
    /// A product group with variants (`ProductGroup`).
    ProductGroup => "ProductGroup",
    fields {
        name => "name",
        description => "description",
        product_group_id => "productGroupID",
        varies_by => "variesBy",
        has_variant => "hasVariant",
        image => "image",
        brand => "brand",
        url => "url",
        aggregate_rating => "aggregateRating",
        review => "review",
        offers => "offers",
        in_language => "inLanguage",
    }
}

schema_object! {
    /// An offer (`Offer`).
    Offer => "Offer",
    fields {
        price => "price",
        price_currency => "priceCurrency",
        availability => "availability",
        url => "url",
        valid_from => "validFrom",
        valid_through => "validThrough",
        price_valid_until => "priceValidUntil",
        item_condition => "itemCondition",
        seller => "seller",
        offered_by => "offeredBy",
        area_served => "areaServed",
        shipping_details => "shippingDetails",
        has_merchant_return_policy => "hasMerchantReturnPolicy",
        price_specification => "priceSpecification",
        category => "category",
        eligible_quantity => "eligibleQuantity",
        eligible_region => "eligibleRegion",
        warranty => "warranty",
        delivery_lead_time => "deliveryLeadTime",
        business_function => "businessFunction",
    }
}

schema_object! {
    /// An aggregate offer (`AggregateOffer`).
    AggregateOffer => "AggregateOffer",
    fields {
        low_price => "lowPrice",
        high_price => "highPrice",
        price_currency => "priceCurrency",
        offer_count => "offerCount",
        offers => "offers",
        availability => "availability",
        url => "url",
        valid_from => "validFrom",
        valid_through => "validThrough",
        shipping_details => "shippingDetails",
        has_merchant_return_policy => "hasMerchantReturnPolicy",
    }
}

schema_object! {
    /// Shipping details for an offer (`OfferShippingDetails`).
    OfferShippingDetails => "OfferShippingDetails",
    fields {
        shipping_rate => "shippingRate",
        shipping_destination => "shippingDestination",
        delivery_time => "deliveryTime",
        shipping_origin => "shippingOrigin",
        does_not_ship => "doesNotShip",
        weight => "weight",
        width => "width",
        height => "height",
        depth => "depth",
        transit_time_label => "transitTimeLabel",
        shipping_settings_link => "shippingSettingsLink",
    }
}

schema_object! {
    /// Handling and transit time (`ShippingDeliveryTime`).
    ShippingDeliveryTime => "ShippingDeliveryTime",
    fields {
        handling_time => "handlingTime",
        transit_time => "transitTime",
        business_days => "businessDays",
        cutoff_time => "cutoffTime",
    }
}

schema_object! {
    /// A destination region (`DefinedRegion`).
    DefinedRegion => "DefinedRegion",
    fields {
        address_country => "addressCountry",
        address_region => "addressRegion",
        postal_code => "postalCode",
        street_address => "streetAddress",
    }
}

schema_object! {
    /// A merchant return policy (`MerchantReturnPolicy`).
    MerchantReturnPolicy => "MerchantReturnPolicy",
    fields {
        applicable_country => "applicableCountry",
        return_policy_category => "returnPolicyCategory",
        merchant_return_days => "merchantReturnDays",
        return_method => "returnMethod",
        return_fees => "returnFees",
        return_shipping_fees_amount => "returnShippingFeesAmount",
        refund_type => "refundType",
        restocking_fee => "restockingFee",
        return_policy_seasonal_override => "returnPolicySeasonalOverride",
    }
}

schema_object! {
    /// A brand (`Brand`).
    Brand => "Brand",
    fields {
        name => "name",
        logo => "logo",
        url => "url",
        description => "description",
        slogan => "slogan",
        same_as => "sameAs",
    }
}

schema_object! {
    /// A unit price (`UnitPriceSpecification`).
    UnitPriceSpecification => "UnitPriceSpecification",
    fields {
        price => "price",
        price_currency => "priceCurrency",
        unit_code => "unitCode",
        unit_text => "unitText",
        reference_quantity => "referenceQuantity",
        valid_from => "validFrom",
        valid_through => "validThrough",
        price_type => "priceType",
        billing_duration => "billingDuration",
        billing_increment => "billingIncrement",
    }
}

schema_object! {
    /// A service (`Service`).
    Service => "Service",
    fields {
        name => "name",
        service_type => "serviceType",
        description => "description",
        provider => "provider",
        area_served => "areaServed",
        available_channel => "availableChannel",
        offers => "offers",
        url => "url",
        image => "image",
        terms_of_service => "termsOfService",
        audience => "audience",
        brand => "brand",
        category => "category",
        hours_available => "hoursAvailable",
        aggregate_rating => "aggregateRating",
    }
}

impl Product {
    /// Appends a review.
    pub fn add_review(self, review: impl Into<Node>) -> Self {
        let Self(node) = self;
        let review: Node = review.into();
        Self(node.push("review", review))
    }

    /// Appends an additional property.
    pub fn additional_property(self, property: impl Into<Node>) -> Self {
        let Self(node) = self;
        let property: Node = property.into();
        Self(node.push("additionalProperty", property))
    }

    /// Appends a variant (for groups expressed as products).
    pub fn variant(self, variant: impl Into<Node>) -> Self {
        let Self(node) = self;
        let variant: Node = variant.into();
        Self(node.push("hasVariant", variant))
    }
}

impl ProductGroup {
    /// Appends a product variant to `hasVariant`.
    pub fn variant(self, variant: impl Into<Node>) -> Self {
        let Self(node) = self;
        let variant: Node = variant.into();
        Self(node.push("hasVariant", variant))
    }

    /// Appends a `variesBy` property.
    pub fn vary_by(self, property: impl Into<String>) -> Self {
        let Self(node) = self;
        let property: String = property.into();
        Self(node.push("variesBy", property))
    }
}

impl Offer {
    /// Appends a shipping detail.
    pub fn shipping(self, shipping: OfferShippingDetails) -> Self {
        let Self(node) = self;
        Self(node.push("shippingDetails", shipping))
    }

    /// Sets the merchant return policy.
    pub fn return_policy(self, policy: MerchantReturnPolicy) -> Self {
        Self(self.0.set("hasMerchantReturnPolicy", policy))
    }
}

impl AggregateOffer {
    /// Appends a nested offer.
    pub fn offer(self, offer: Offer) -> Self {
        let Self(node) = self;
        Self(node.push("offers", offer))
    }
}

impl Service {
    /// Appends an offer.
    pub fn offer(self, offer: Offer) -> Self {
        let Self(node) = self;
        Self(node.push("offers", offer))
    }
}
