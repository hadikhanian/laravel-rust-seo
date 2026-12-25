use laravel::head::Head;
use laravel_seo::schema::*;
use laravel_seo::{
    IdRef, JsonLdMode, Node, SeoConfig, SeoContext, SeoDocument, SeoPage, Severity, escape_json_ld,
};
use serde_json::{Map, Value, json};

fn typed<T: Into<Node>>(value: T, expected_type: &str, keys: &[&str]) -> Value {
    let node: Node = value.into();
    let value = node.to_value();
    assert_eq!(
        value["@type"], expected_type,
        "unexpected @type for {value}"
    );
    for key in keys {
        assert!(
            value.get(*key).is_some(),
            "missing `{key}` in {value} for {expected_type}"
        );
    }
    value
}

#[test]
fn editorial_schemas_cover_all_thirteen_types() {
    let person = Person::new().name("Alice");

    let article = typed(
        Article::new()
            .headline("Article headline")
            .article_body("Body")
            .author(person.clone())
            .date_published("2026-01-01T00:00:00Z")
            .date_modified("2026-01-02T00:00:00Z")
            .tag("rust"),
        "Article",
        &[
            "headline",
            "articleBody",
            "author",
            "datePublished",
            "dateModified",
            "keywords",
        ],
    );
    assert_eq!(article["author"]["@type"], "Person");

    typed(
        NewsArticle::new()
            .headline("News")
            .dateline("Tehran")
            .print_section("World"),
        "NewsArticle",
        &["headline", "dateline", "printSection"],
    );
    typed(
        BlogPosting::new()
            .headline("Blog")
            .article_body("Post body")
            .blog_id("blog-1"),
        "BlogPosting",
        &["headline", "articleBody", "blogId"],
    );
    typed(
        TechArticle::new()
            .headline("Tech")
            .dependencies("Rust 1.99")
            .proficiencies("Intermediate"),
        "TechArticle",
        &["headline", "dependencies", "proficiencies"],
    );
    typed(
        ScholarlyArticle::new()
            .headline("Paper")
            .issn("1234-5678")
            .page_start(1)
            .page_end(12),
        "ScholarlyArticle",
        &["headline", "issn", "pageStart", "pageEnd"],
    );
    typed(
        Report::new()
            .headline("Report")
            .report_number("R-2026-01")
            .author(person.clone()),
        "Report",
        &["headline", "reportNumber", "author"],
    );
    typed(
        LiveBlogPosting::new()
            .headline("Live")
            .coverage_start_time("2026-01-01T10:00:00Z")
            .coverage_end_time("2026-01-01T12:00:00Z")
            .update(Article::new().headline("Update")),
        "LiveBlogPosting",
        &[
            "headline",
            "coverageStartTime",
            "coverageEndTime",
            "liveBlogUpdate",
        ],
    );
    typed(
        DiscussionForumPosting::new()
            .headline("Question")
            .text("How does it work?")
            .author(person.clone())
            .comment(Comment::new().text("Like this.")),
        "DiscussionForumPosting",
        &["headline", "text", "author", "comment"],
    );
    typed(
        SocialMediaPosting::new()
            .article_body("A post")
            .shared_content("https://example.com/post")
            .author(person.clone()),
        "SocialMediaPosting",
        &["articleBody", "sharedContent", "author"],
    );
    let review = typed(
        Review::new()
            .name("Great product")
            .item_reviewed(Product::new().name("Shoes"))
            .review_body("Comfortable.")
            .review_rating(AggregateRating::new().rating_value(5).best_rating(5))
            .author(person.clone()),
        "Review",
        &[
            "name",
            "itemReviewed",
            "reviewBody",
            "reviewRating",
            "author",
        ],
    );
    assert_eq!(review["itemReviewed"]["@type"], "Product");
    assert_eq!(review["reviewRating"]["@type"], "AggregateRating");

    let critic = typed(
        CriticReview::new()
            .name("Critic verdict")
            .item_reviewed(Movie::new().name("Film"))
            .review_body("Excellent.")
            .review_rating(AggregateRating::new().rating_value(4.5))
            .review_aspect("Direction"),
        "CriticReview",
        &[
            "name",
            "itemReviewed",
            "reviewBody",
            "reviewRating",
            "reviewAspect",
        ],
    );
    assert_eq!(critic["itemReviewed"]["@type"], "Movie");

    typed(
        Comment::new()
            .text("Nice")
            .author(person.clone())
            .upvote_count(3)
            .parent_item(Comment::new().text("Parent")),
        "Comment",
        &["text", "author", "upvoteCount", "parentItem"],
    );
    typed(
        ClaimReview::new()
            .name("Fact check")
            .claim_reviewed("A claim")
            .item_reviewed(Organization::new().name("Publisher"))
            .review_body("False")
            .review_rating(AggregateRating::new().rating_value(1)),
        "ClaimReview",
        &[
            "name",
            "claimReviewed",
            "itemReviewed",
            "reviewBody",
            "reviewRating",
        ],
    );
}

#[test]
fn page_schemas_cover_all_seventeen_types() {
    let website = typed(
        WebSite::new()
            .name("Example")
            .url("https://example.com")
            .in_language("en")
            .search_action(
                SearchAction::new()
                    .target("https://example.com/search?q={search_term_string}")
                    .query_input("required name=search_term_string"),
            ),
        "WebSite",
        &["name", "url", "inLanguage", "potentialAction"],
    );
    assert_eq!(website["potentialAction"]["@type"], "SearchAction");
    assert_eq!(
        website["potentialAction"]["query-input"],
        "required name=search_term_string"
    );

    for (value, expected, keys) in [
        (
            Node::from(
                WebPage::new()
                    .name("Page")
                    .url("https://example.com/page")
                    .breadcrumb(BreadcrumbList::new().item(ListItem::new().name("Home")))
                    .main_entity(Article::new().headline("A")),
            ),
            "WebPage",
            vec!["name", "url", "breadcrumb", "mainEntity"],
        ),
        (
            Node::from(
                AboutPage::new()
                    .name("About")
                    .main_entity(Organization::new().name("Org")),
            ),
            "AboutPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                ContactPage::new()
                    .name("Contact")
                    .main_entity(ContactPoint::new().email("a@example.com")),
            ),
            "ContactPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                CollectionPage::new()
                    .name("Collection")
                    .has_part(Article::new().headline("A")),
            ),
            "CollectionPage",
            vec!["name", "hasPart"],
        ),
        (
            Node::from(
                SearchResultsPage::new()
                    .name("Search")
                    .main_entity(ItemList::new().name("Results")),
            ),
            "SearchResultsPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                ProfilePage::new()
                    .name("Profile")
                    .main_entity(Person::new().name("Alice")),
            ),
            "ProfilePage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                ItemPage::new()
                    .name("Item")
                    .main_entity(Product::new().name("Shoes")),
            ),
            "ItemPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                CheckoutPage::new()
                    .name("Checkout")
                    .main_entity(Offer::new().price(10)),
            ),
            "CheckoutPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                FAQPage::new().name("FAQ").question(
                    Question::new()
                        .name("Is it free?")
                        .accepted_answer(Answer::new().text("Yes.")),
                ),
            ),
            "FAQPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                QAPage::new().name("Q&A").question(
                    Question::new()
                        .name("How?")
                        .accepted_answer(Answer::new().text("Thus.")),
                ),
            ),
            "QAPage",
            vec!["name", "mainEntity"],
        ),
        (
            Node::from(
                BreadcrumbList::new()
                    .name("Breadcrumb")
                    .item(
                        ListItem::new()
                            .position(1)
                            .name("Home")
                            .item("https://example.com/"),
                    )
                    .item(
                        ListItem::new()
                            .position(2)
                            .name("Blog")
                            .item("https://example.com/blog"),
                    ),
            ),
            "BreadcrumbList",
            vec!["name", "itemListElement"],
        ),
        (
            Node::from(
                ItemList::new()
                    .name("List")
                    .item_list_order("https://schema.org/ItemListOrderAscending")
                    .item(ListItem::new().position(1).name("One")),
            ),
            "ItemList",
            vec!["name", "itemListElement", "itemListOrder"],
        ),
        (
            Node::from(
                SiteNavigationElement::new()
                    .name("Main nav")
                    .url("https://example.com/nav")
                    .has_part(SiteNavigationElement::new().name("Docs")),
            ),
            "SiteNavigationElement",
            vec!["name", "url", "hasPart"],
        ),
        (
            Node::from(
                SpecialAnnouncement::new()
                    .name("Announcement")
                    .text("Important update")
                    .date_posted("2026-01-01")
                    .announcement_location(Place::new().name("City")),
            ),
            "SpecialAnnouncement",
            vec!["name", "text", "datePosted", "announcementLocation"],
        ),
        (
            Node::from(
                MedicalWebPage::new()
                    .name("Medical")
                    .about("Condition")
                    .last_reviewed("2026-01-01")
                    .reviewed_by(Person::new().name("Dr. A")),
            ),
            "MedicalWebPage",
            vec!["name", "about", "lastReviewed", "reviewedBy"],
        ),
        (
            Node::from(
                HealthTopicContent::new()
                    .name("Health topic")
                    .health_condition("Condition")
                    .has_part(MedicalWebPage::new().name("Overview")),
            ),
            "HealthTopicContent",
            vec!["name", "healthCondition", "hasPart"],
        ),
    ] {
        let rendered = value.to_value();
        assert_eq!(rendered["@type"], expected);
        for key in keys {
            assert!(
                rendered.get(key).is_some(),
                "missing `{key}` in {rendered} for {expected}"
            );
        }
    }

    let faq = Node::from(
        FAQPage::new().question(
            Question::new()
                .name("Is it free?")
                .accepted_answer(Answer::new().text("Yes.")),
        ),
    )
    .to_value();
    assert_eq!(faq["mainEntity"][0]["@type"], "Question");
    assert_eq!(faq["mainEntity"][0]["acceptedAnswer"]["@type"], "Answer");

    let trail =
        Node::from(BreadcrumbList::new().item(ListItem::new().position(1).name("Home").item("/")))
            .to_value();
    assert_eq!(trail["itemListElement"][0]["@type"], "ListItem");
    assert_eq!(trail["itemListElement"][0]["position"], 1);
}

#[test]
fn commerce_schemas_cover_all_types_and_nested_shipping() {
    let shipping = OfferShippingDetails::new()
        .shipping_rate(MonetaryAmount::new().currency("USD").value(5))
        .shipping_destination(
            DefinedRegion::new()
                .address_country("US")
                .address_region("CA")
                .postal_code("94105"),
        )
        .delivery_time(
            ShippingDeliveryTime::new()
                .handling_time(
                    QuantitativeValue::new()
                        .min_value(0)
                        .max_value(2)
                        .unit_code("DAY"),
                )
                .transit_time(
                    QuantitativeValue::new()
                        .min_value(1)
                        .max_value(5)
                        .unit_code("DAY"),
                ),
        );
    let shipping_value = typed(
        shipping.clone(),
        "OfferShippingDetails",
        &["shippingRate", "shippingDestination", "deliveryTime"],
    );
    assert_eq!(
        shipping_value["shippingDestination"]["@type"],
        "DefinedRegion"
    );
    assert_eq!(
        shipping_value["deliveryTime"]["@type"],
        "ShippingDeliveryTime"
    );
    assert_eq!(
        shipping_value["deliveryTime"]["handlingTime"]["@type"],
        "QuantitativeValue"
    );

    let return_policy = typed(
        MerchantReturnPolicy::new()
            .applicable_country("US")
            .return_policy_category("https://schema.org/MerchantReturnFiniteReturnWindow")
            .merchant_return_days(30)
            .return_method("https://schema.org/ReturnByMail")
            .return_fees("https://schema.org/FreeReturn")
            .return_shipping_fees_amount(MonetaryAmount::new().currency("USD").value(0)),
        "MerchantReturnPolicy",
        &[
            "applicableCountry",
            "returnPolicyCategory",
            "merchantReturnDays",
            "returnMethod",
            "returnFees",
            "returnShippingFeesAmount",
        ],
    );
    assert_eq!(
        return_policy["returnShippingFeesAmount"]["@type"],
        "MonetaryAmount"
    );

    let offer_entity = Offer::new()
        .price(49.99)
        .price_currency("USD")
        .availability("https://schema.org/InStock")
        .url("https://example.com/product")
        .valid_from("2026-01-01")
        .valid_through("2026-12-31")
        .item_condition("https://schema.org/NewCondition")
        .shipping(shipping.clone())
        .return_policy(MerchantReturnPolicy::new().applicable_country("US"));
    let offer = typed(
        offer_entity.clone(),
        "Offer",
        &[
            "price",
            "priceCurrency",
            "availability",
            "url",
            "validFrom",
            "validThrough",
            "itemCondition",
            "shippingDetails",
            "hasMerchantReturnPolicy",
        ],
    );
    assert_eq!(offer["shippingDetails"][0]["@type"], "OfferShippingDetails");
    assert_eq!(
        offer["hasMerchantReturnPolicy"]["@type"],
        "MerchantReturnPolicy"
    );

    let brand = typed(
        Brand::new()
            .name("Example")
            .logo("/logo.png")
            .url("https://example.com"),
        "Brand",
        &["name", "logo", "url"],
    );

    let product = typed(
        Product::new()
            .name("Shoes")
            .description("Trail shoes")
            .sku("SKU-1")
            .gtin13("1234567890123")
            .mpn("MPN-1")
            .brand(brand.clone())
            .image(ImageObject::new().url("/shoe.jpg"))
            .offers(offer_entity.clone())
            .aggregate_rating(AggregateRating::new().rating_value(4.8).review_count(120))
            .category("Shoes")
            .additional_property(
                Node::new("PropertyValue")
                    .set("name", "Material")
                    .set("value", "Leather"),
            ),
        "Product",
        &[
            "name",
            "sku",
            "gtin13",
            "brand",
            "image",
            "offers",
            "aggregateRating",
            "category",
        ],
    );
    assert_eq!(product["brand"]["@type"], "Brand");
    assert_eq!(product["offers"]["@type"], "Offer");

    let group = typed(
        ProductGroup::new()
            .name("Shoes group")
            .product_group_id("group-1")
            .varies_by(["color", "size"])
            .has_variant(Product::new().name("Shoes red")),
        "ProductGroup",
        &["name", "productGroupID", "variesBy", "hasVariant"],
    );
    assert_eq!(group["hasVariant"]["@type"], "Product");

    let aggregate = typed(
        AggregateOffer::new()
            .low_price(10)
            .high_price(50)
            .price_currency("USD")
            .offer_count(4)
            .offer(offer_entity.clone()),
        "AggregateOffer",
        &[
            "lowPrice",
            "highPrice",
            "priceCurrency",
            "offerCount",
            "offers",
        ],
    );
    assert_eq!(aggregate["offers"][0]["@type"], "Offer");

    typed(
        UnitPriceSpecification::new()
            .price(12.5)
            .price_currency("USD")
            .unit_code("KGM")
            .unit_text("per kg")
            .reference_quantity(QuantitativeValue::new().value(1)),
        "UnitPriceSpecification",
        &[
            "price",
            "priceCurrency",
            "unitCode",
            "unitText",
            "referenceQuantity",
        ],
    );

    typed(
        Service::new()
            .name("Consulting")
            .service_type("SEO audit")
            .provider(Organization::new().name("Example"))
            .area_served("Worldwide")
            .offer(offer_entity),
        "Service",
        &["name", "serviceType", "provider", "areaServed", "offers"],
    );
}

#[test]
fn recipe_and_howto_schemas_include_durations_steps_and_nutrition() {
    let video = VideoObject::new()
        .name("Recipe video")
        .thumbnail_url("https://example.com/thumb.jpg")
        .upload_date("2026-01-01T00:00:00Z")
        .content_url("https://example.com/recipe.mp4");
    let recipe = typed(
        Recipe::new()
            .name("Persian rice")
            .description("Fragrant rice")
            .image(ImageObject::new().url("/rice.jpg"))
            .author(Person::new().name("Chef"))
            .prep_time("PT15M")
            .cook_time("PT30M")
            .total_time("PT45M")
            .recipe_yield("4 servings")
            .ingredient("2 cups rice")
            .ingredient("3 cups water")
            .category("Dinner")
            .cuisine("Persian")
            .instruction(HowToStep::new().name("Measure").text("Rinse the rice."))
            .instruction(
                HowToSection::new()
                    .name("Cook")
                    .add_step(HowToStep::new().name("Boil").text("Boil until tender.")),
            )
            .diet(RestrictedDiet::Vegetarian)
            .nutrition_info(
                NutritionInformation::new()
                    .calories("300 kcal")
                    .carbohydrate_content("60 g")
                    .serving_size("1 bowl"),
            )
            .video(video.clone())
            .keywords("rice, persian")
            .in_language("en"),
        "Recipe",
        &[
            "name",
            "description",
            "image",
            "author",
            "prepTime",
            "cookTime",
            "totalTime",
            "recipeYield",
            "recipeIngredient",
            "recipeCategory",
            "recipeCuisine",
            "recipeInstructions",
            "suitableForDiet",
            "nutrition",
            "video",
        ],
    );
    assert_eq!(recipe["prepTime"], "PT15M");
    assert_eq!(recipe["cookTime"], "PT30M");
    assert_eq!(recipe["totalTime"], "PT45M");
    assert_eq!(recipe["recipeYield"], "4 servings");
    assert_eq!(recipe["recipeIngredient"][0], "2 cups rice");
    assert_eq!(recipe["recipeCategory"][0], "Dinner");
    assert_eq!(recipe["recipeCuisine"][0], "Persian");
    assert_eq!(recipe["suitableForDiet"], "VegetarianDiet");
    assert_eq!(recipe["recipeInstructions"][0]["@type"], "HowToStep");
    assert_eq!(recipe["recipeInstructions"][1]["@type"], "HowToSection");
    assert_eq!(
        recipe["recipeInstructions"][1]["itemListElement"][0]["@type"],
        "HowToStep"
    );
    assert_eq!(recipe["nutrition"]["@type"], "NutritionInformation");
    assert_eq!(recipe["nutrition"]["calories"], "300 kcal");
    assert_eq!(recipe["video"]["@type"], "VideoObject");

    assert_eq!(RestrictedDiet::GlutenFree.as_str(), "GlutenFreeDiet");
    assert_eq!(RestrictedDiet::Vegan.as_str(), "VeganDiet");
    assert_eq!(
        RestrictedDiet::Custom("LowFODMAPDiet".to_owned()).as_str(),
        "LowFODMAPDiet"
    );

    let howto = typed(
        HowTo::new()
            .name("Change a tire")
            .description("Step by step")
            .image(ImageObject::new().url("/tire.jpg"))
            .total_time("PT10M")
            .estimated_cost(MonetaryAmount::new().currency("USD").value(20))
            .add_step(HowToStep::new().name("Park").text("Park safely."))
            .add_step(
                HowToSection::new()
                    .name("Replace")
                    .add_step(HowToStep::new().name("Loosen").text("Loosen the nuts.")),
            )
            .add_tool(HowToTool::new().name("Jack"))
            .add_supply(
                HowToSupply::new()
                    .name("Spare tire")
                    .estimated_cost(MonetaryAmount::new().currency("USD").value(100)),
            )
            .yield_amount("1 tire"),
        "HowTo",
        &[
            "name",
            "description",
            "image",
            "totalTime",
            "estimatedCost",
            "step",
            "tool",
            "supply",
            "yield",
        ],
    );
    assert_eq!(howto["totalTime"], "PT10M");
    assert_eq!(howto["estimatedCost"]["@type"], "MonetaryAmount");
    assert_eq!(howto["step"][0]["@type"], "HowToStep");
    assert_eq!(howto["step"][1]["@type"], "HowToSection");
    assert_eq!(howto["tool"][0]["@type"], "HowToTool");
    assert_eq!(howto["supply"][0]["@type"], "HowToSupply");
    assert_eq!(howto["yield"], "1 tire");

    typed(HowToTool::new().name("Pan"), "HowToTool", &["name"]);
    typed(HowToSupply::new().name("Flour"), "HowToSupply", &["name"]);
    typed(
        HowToSection::new()
            .name("S")
            .add_step(HowToStep::new().name("Step")),
        "HowToSection",
        &["itemListElement"],
    );
}

#[test]
fn place_and_people_schemas_cover_all_five_types_and_local_business_kinds() {
    let address = PostalAddress::new()
        .street_address("1 Main St")
        .address_locality("Tehran")
        .address_region("Tehran")
        .postal_code("12345")
        .address_country("IR");
    let address_value = typed(
        address.clone(),
        "PostalAddress",
        &[
            "streetAddress",
            "addressLocality",
            "addressRegion",
            "postalCode",
            "addressCountry",
        ],
    );
    assert_eq!(address_value["addressLocality"], "Tehran");

    let geo = GeoCoordinates::new()
        .latitude(35.7)
        .longitude(51.4)
        .elevation(1200);
    let geo_value = typed(
        geo.clone(),
        "GeoCoordinates",
        &["latitude", "longitude", "elevation"],
    );
    assert_eq!(geo_value["latitude"], 35.7);

    let hours = OpeningHoursSpecification::new()
        .day_of_week("Monday")
        .opens("09:00")
        .closes("17:00");
    typed(
        hours.clone(),
        "OpeningHoursSpecification",
        &["dayOfWeek", "opens", "closes"],
    );

    let org = typed(
        Organization::new()
            .name("Example")
            .legal_name("Example LLC")
            .url("https://example.com")
            .logo(ImageObject::new().url("/logo.png"))
            .address(address.clone())
            .contact(
                ContactPoint::new()
                    .telephone("+98 21 0000")
                    .contact_type("customer service"),
            )
            .same("https://x.com/example")
            .founding_date("2020-01-01")
            .tax_id("TAX-1")
            .knows_about("SEO"),
        "Organization",
        &[
            "name",
            "legalName",
            "url",
            "logo",
            "address",
            "contactPoint",
            "sameAs",
            "foundingDate",
            "taxID",
            "knowsAbout",
        ],
    );
    assert_eq!(org["contactPoint"][0]["@type"], "ContactPoint");
    assert_eq!(org["sameAs"][0], "https://x.com/example");

    typed(
        Corporation::new()
            .name("Example Corp")
            .ticker_symbol("EXM")
            .address(address.clone())
            .same("https://x.com/corp"),
        "Corporation",
        &["name", "tickerSymbol", "address", "sameAs"],
    );

    let kinds = [
        (LocalBusinessKind::Store, "Store"),
        (LocalBusinessKind::Restaurant, "Restaurant"),
        (LocalBusinessKind::Bakery, "Bakery"),
        (LocalBusinessKind::CafeOrCoffeeShop, "CafeOrCoffeeShop"),
        (LocalBusinessKind::Hotel, "Hotel"),
        (LocalBusinessKind::MedicalClinic, "MedicalClinic"),
        (LocalBusinessKind::Dentist, "Dentist"),
        (LocalBusinessKind::Pharmacy, "Pharmacy"),
        (LocalBusinessKind::AutoDealer, "AutoDealer"),
        (LocalBusinessKind::RealEstateAgent, "RealEstateAgent"),
        (LocalBusinessKind::LegalService, "LegalService"),
        (LocalBusinessKind::FinancialService, "FinancialService"),
        (
            LocalBusinessKind::HealthAndBeautyBusiness,
            "HealthAndBeautyBusiness",
        ),
        (
            LocalBusinessKind::HomeAndConstructionBusiness,
            "HomeAndConstructionBusiness",
        ),
        (
            LocalBusinessKind::SportsActivityLocation,
            "SportsActivityLocation",
        ),
    ];
    for (kind, expected) in kinds {
        let value = typed(
            LocalBusiness::with_kind(kind)
                .name("Local")
                .address(address.clone()),
            expected,
            &["name", "address"],
        );
        assert_eq!(value["@type"], expected);
    }
    assert_eq!(
        LocalBusinessKind::Custom("Winery".to_owned()).as_str(),
        "Winery"
    );

    let business = typed(
        LocalBusiness::new()
            .kind(LocalBusinessKind::Restaurant)
            .name("Cafe")
            .telephone("+98 21 1111")
            .price_range("$$")
            .address(address.clone())
            .geo(geo.clone())
            .hours(hours.clone())
            .opening_hours("Mo-Fr 09:00-17:00")
            .makes_offer(Offer::new().price(10).price_currency("USD")),
        "Restaurant",
        &[
            "name",
            "telephone",
            "priceRange",
            "address",
            "geo",
            "openingHoursSpecification",
            "openingHours",
            "makesOffer",
        ],
    );
    assert_eq!(business["address"]["@type"], "PostalAddress");
    assert_eq!(business["geo"]["@type"], "GeoCoordinates");
    assert_eq!(
        business["openingHoursSpecification"][0]["@type"],
        "OpeningHoursSpecification"
    );
    assert_eq!(business["makesOffer"]["@type"], "Offer");

    typed(
        Place::new()
            .name("Tehran")
            .address(address.clone())
            .geo(geo)
            .contained_in_place(Place::new().name("Iran"))
            .public_access(true),
        "Place",
        &["name", "address", "geo", "containedInPlace", "publicAccess"],
    );

    typed(
        Person::new()
            .name("Alice")
            .given_name("Alice")
            .family_name("Smith")
            .job_title("Engineer")
            .works_for(org)
            .same("https://x.com/alice")
            .knows_about("SEO"),
        "Person",
        &[
            "name",
            "givenName",
            "familyName",
            "jobTitle",
            "worksFor",
            "sameAs",
            "knowsAbout",
        ],
    );
}

#[test]
fn event_and_job_schemas_cover_kinds_statuses_and_nested_entities() {
    let event_kinds = [
        (EventKind::Event, "Event"),
        (EventKind::MusicEvent, "MusicEvent"),
        (EventKind::BusinessEvent, "BusinessEvent"),
        (EventKind::SportsEvent, "SportsEvent"),
        (EventKind::EducationEvent, "EducationEvent"),
        (EventKind::ExhibitionEvent, "ExhibitionEvent"),
        (EventKind::Festival, "Festival"),
        (EventKind::SaleEvent, "SaleEvent"),
        (EventKind::SocialEvent, "SocialEvent"),
        (EventKind::TheaterEvent, "TheaterEvent"),
        (EventKind::DeliveryEvent, "DeliveryEvent"),
    ];
    for (kind, expected) in event_kinds {
        let value = typed(
            Event::with_kind(kind)
                .name("Event")
                .start_date("2026-05-01T19:00:00Z"),
            expected,
            &["name", "startDate"],
        );
        assert_eq!(value["@type"], expected);
    }
    assert_eq!(
        EventKind::Custom("ComedyEvent".to_owned()).as_str(),
        "ComedyEvent"
    );
    assert_eq!(
        EventAttendanceMode::Offline.as_str(),
        "OfflineEventAttendanceMode"
    );
    assert_eq!(
        EventAttendanceMode::Online.as_str(),
        "OnlineEventAttendanceMode"
    );
    assert_eq!(
        EventAttendanceMode::Mixed.as_str(),
        "MixedEventAttendanceMode"
    );
    assert_eq!(EventStatus::Scheduled.as_str(), "EventScheduled");
    assert_eq!(EventStatus::Cancelled.as_str(), "EventCancelled");
    assert_eq!(EventStatus::MovedOnline.as_str(), "EventMovedOnline");
    assert_eq!(EventStatus::Postponed.as_str(), "EventPostponed");
    assert_eq!(EventStatus::Rescheduled.as_str(), "EventRescheduled");

    let event = typed(
        Event::with_kind(EventKind::MusicEvent)
            .name("Concert")
            .description("Live music")
            .start_date("2026-05-01T19:00:00Z")
            .end_date("2026-05-01T22:00:00Z")
            .event_attendance_mode(EventAttendanceMode::Mixed)
            .event_status(EventStatus::Scheduled)
            .location(Place::new().name("Hall"))
            .virtual_location(VirtualLocation::new().url("https://stream.example.com/live"))
            .organizer(
                Organizer::new()
                    .name("Example Live")
                    .url("https://example.com"),
            )
            .add_performer(Performer::new().name("The Band"))
            .add_offer(
                Offer::new()
                    .price(25)
                    .price_currency("USD")
                    .availability("https://schema.org/InStock"),
            )
            .image(ImageObject::new().url("/concert.jpg"))
            .url("https://example.com/concert")
            .is_accessible_for_free(false),
        "MusicEvent",
        &[
            "name",
            "description",
            "startDate",
            "endDate",
            "eventAttendanceMode",
            "eventStatus",
            "location",
            "virtualLocation",
            "organizer",
            "performer",
            "offers",
            "image",
            "url",
            "isAccessibleForFree",
        ],
    );
    assert_eq!(event["eventAttendanceMode"], "MixedEventAttendanceMode");
    assert_eq!(event["eventStatus"], "EventScheduled");
    assert_eq!(event["location"]["@type"], "Place");
    assert_eq!(event["virtualLocation"]["@type"], "VirtualLocation");
    assert_eq!(event["organizer"]["@type"], "Organization");
    assert_eq!(event["performer"][0]["@type"], "PerformingGroup");
    assert_eq!(event["offers"][0]["@type"], "Offer");

    typed(
        VirtualLocation::new()
            .name("Zoom")
            .url("https://zoom.example.com"),
        "VirtualLocation",
        &["name", "url"],
    );
    typed(Performer::new().name("Band"), "PerformingGroup", &["name"]);
    typed(Organizer::new().name("Org"), "Organization", &["name"]);

    let job = typed(
        JobPosting::new()
            .title("Rust Engineer")
            .description("Build web services")
            .date_posted("2026-01-01")
            .valid_through("2026-06-01")
            .employment_type("FULL_TIME")
            .hiring_organization(Organization::new().name("Example"))
            .job_location(Place::new().name("Remote"))
            .telecommute()
            .applicant_location_requirements("Worldwide")
            .base_salary(
                MonetaryAmount::new()
                    .currency("USD")
                    .value(120000)
                    .unit_text("YEAR"),
            )
            .benefits("Insurance")
            .in_language("en"),
        "JobPosting",
        &[
            "title",
            "description",
            "datePosted",
            "validThrough",
            "employmentType",
            "hiringOrganization",
            "jobLocation",
            "jobLocationType",
            "applicantLocationRequirements",
            "baseSalary",
            "benefits",
        ],
    );
    assert_eq!(job["jobLocationType"], "TELECOMMUTE");
    assert_eq!(job["baseSalary"]["@type"], "MonetaryAmount");
    assert_eq!(job["hiringOrganization"]["@type"], "Organization");
    assert_eq!(job["jobLocation"]["@type"], "Place");

    let instance = CourseInstance::new()
        .name("Spring 2026")
        .course_mode("online")
        .start_date("2026-03-01")
        .end_date("2026-06-01")
        .location("Online")
        .instructor(Person::new().name("Instructor"));
    let instance_value = typed(
        instance.clone(),
        "CourseInstance",
        &[
            "name",
            "courseMode",
            "startDate",
            "endDate",
            "location",
            "instructor",
        ],
    );
    assert_eq!(instance_value["instructor"]["@type"], "Person");

    typed(
        Course::new()
            .name("SEO 101")
            .description("Learn SEO")
            .provider(Organization::new().name("Example"))
            .course_code("SEO-101")
            .educational_level("Beginner")
            .teaches("SEO")
            .instance(instance),
        "Course",
        &[
            "name",
            "description",
            "provider",
            "courseCode",
            "educationalLevel",
            "teaches",
            "hasCourseInstance",
        ],
    );

    typed(
        LearningResource::new()
            .name("Guide")
            .learning_resource_type("Article")
            .interactivity_type("active")
            .educational_level("Beginner")
            .teaches("SEO")
            .is_accessible_for_free(true),
        "LearningResource",
        &[
            "name",
            "learningResourceType",
            "interactivityType",
            "educationalLevel",
            "teaches",
            "isAccessibleForFree",
        ],
    );

    typed(
        Quiz::new()
            .name("SEO quiz")
            .learning_resource_type("Quiz")
            .educational_level("Beginner")
            .number_of_questions(10)
            .teaches("SEO")
            .assesses("Knowledge")
            .is_accessible_for_free(true),
        "Quiz",
        &[
            "name",
            "learningResourceType",
            "educationalLevel",
            "numberOfQuestions",
            "teaches",
            "assesses",
            "isAccessibleForFree",
        ],
    );
}

#[test]
fn media_schemas_cover_all_twenty_one_types() {
    let creator = Person::new().name("Creator");
    let video = typed(
        VideoObject::new()
            .name("Video")
            .description("A video")
            .thumbnail_url("https://example.com/thumb.jpg")
            .upload_date("2026-01-01T00:00:00Z")
            .duration("PT2M")
            .content_url("https://example.com/video.mp4")
            .embed_url("https://example.com/embed")
            .creator(creator.clone())
            .publisher(Organization::new().name("Example"))
            .clip(
                Clip::new()
                    .name("Intro")
                    .start_offset("PT0S")
                    .end_offset("PT15S"),
            )
            .interaction(
                InteractionCounter::new()
                    .interaction_type("https://schema.org/WatchAction")
                    .user_interaction_count(1000),
            )
            .seek_action(
                SeekToAction::new()
                    .target("https://example.com/video?t={seek_to_sec}")
                    .start_offset_input("required name=seek_to_sec"),
            )
            .broadcast_of_event(BroadcastEvent::new().name("Live").is_live_broadcast(false)),
        "VideoObject",
        &[
            "name",
            "description",
            "thumbnailUrl",
            "uploadDate",
            "duration",
            "contentUrl",
            "embedUrl",
            "creator",
            "publisher",
            "hasPart",
            "interactionStatistic",
            "potentialAction",
            "broadcastOfEvent",
        ],
    );
    assert_eq!(video["hasPart"][0]["@type"], "Clip");
    assert_eq!(
        video["interactionStatistic"][0]["@type"],
        "InteractionCounter"
    );
    assert_eq!(video["potentialAction"]["@type"], "SeekToAction");
    assert_eq!(video["broadcastOfEvent"]["@type"], "BroadcastEvent");
    assert_eq!(
        video["potentialAction"]["startOffset-input"],
        "required name=seek_to_sec"
    );

    typed(
        Clip::new()
            .name("Clip")
            .start_offset("PT0S")
            .end_offset("PT10S")
            .url("https://example.com/clip")
            .music_by(creator.clone()),
        "Clip",
        &["name", "startOffset", "endOffset", "url", "musicBy"],
    );
    typed(
        BroadcastEvent::new()
            .name("Broadcast")
            .start_date("2026-01-01T10:00:00Z")
            .is_live_broadcast(true)
            .video_format("HD"),
        "BroadcastEvent",
        &["name", "startDate", "isLiveBroadcast", "videoFormat"],
    );
    typed(
        SeekToAction::new()
            .target("https://example.com/video?t={seek_to_sec}")
            .start_offset_input("required name=seek_to_sec"),
        "SeekToAction",
        &["target", "startOffset-input"],
    );

    let audio = AudioObject::new()
        .name("Audio")
        .description("A podcast episode")
        .content_url("https://example.com/audio.mp3")
        .duration("PT30M")
        .upload_date("2026-01-01T00:00:00Z")
        .encoding_format("audio/mpeg")
        .creator(creator.clone());
    let audio_value = typed(
        audio.clone(),
        "AudioObject",
        &[
            "name",
            "description",
            "contentUrl",
            "duration",
            "uploadDate",
            "encodingFormat",
            "creator",
        ],
    );
    assert_eq!(audio_value["creator"]["@type"], "Person");

    let episode = PodcastEpisode::new()
        .name("Episode 1")
        .episode_number(1)
        .season_number(1)
        .associated_media(audio)
        .part_of_series(IdRef::new("https://example.com/#podcast"));
    let episode_value = typed(
        episode.clone(),
        "PodcastEpisode",
        &[
            "name",
            "episodeNumber",
            "seasonNumber",
            "associatedMedia",
            "partOfSeries",
        ],
    );
    assert_eq!(episode_value["associatedMedia"]["@type"], "AudioObject");
    assert_eq!(
        episode_value["partOfSeries"]["@id"],
        "https://example.com/#podcast"
    );

    let series = typed(
        PodcastSeries::new()
            .name("Podcast")
            .description("A show")
            .url("https://example.com/podcast")
            .image("/podcast.jpg")
            .author(creator.clone())
            .publisher(Organization::new().name("Example"))
            .web_feed("https://example.com/feed.xml")
            .episode(episode),
        "PodcastSeries",
        &[
            "name",
            "description",
            "url",
            "image",
            "author",
            "publisher",
            "webFeed",
            "hasPart",
        ],
    );
    assert_eq!(series["hasPart"][0]["@type"], "PodcastEpisode");

    typed(
        MusicRecording::new()
            .name("Track")
            .duration("PT3M")
            .by_artist(MusicGroup::new().name("Band"))
            .in_album(MusicAlbum::new().name("Album"))
            .isrc_code("US-ABC-26-00001"),
        "MusicRecording",
        &["name", "duration", "byArtist", "inAlbum", "isrcCode"],
    );
    let album = typed(
        MusicAlbum::new()
            .name("Album")
            .by_artist(MusicGroup::new().name("Band"))
            .album_production_type("StudioAlbum")
            .num_tracks(10)
            .add_track(MusicRecording::new().name("Track"))
            .record_label("Label"),
        "MusicAlbum",
        &[
            "name",
            "byArtist",
            "albumProductionType",
            "numTracks",
            "track",
            "recordLabel",
        ],
    );
    assert_eq!(album["track"][0]["@type"], "MusicRecording");

    let group = typed(
        MusicGroup::new()
            .name("Band")
            .genre("Rock")
            .add_member(Person::new().name("Singer"))
            .founding_location(Place::new().name("City")),
        "MusicGroup",
        &["name", "genre", "member", "foundingLocation"],
    );
    assert_eq!(group["member"][0]["@type"], "Person");

    typed(
        Book::new()
            .name("Book")
            .author(Person::new().name("Author"))
            .isbn("978-1-2345-6789-0")
            .number_of_pages(320)
            .book_edition("1st")
            .book_format("EBook")
            .publisher(Organization::new().name("Publisher")),
        "Book",
        &[
            "name",
            "author",
            "isbn",
            "numberOfPages",
            "bookEdition",
            "bookFormat",
            "publisher",
        ],
    );
    typed(
        Movie::new()
            .name("Movie")
            .director(Person::new().name("Director"))
            .actor(creator.clone())
            .duration("PT2H")
            .trailer(VideoObject::new().name("Trailer"))
            .content_rating("PG"),
        "Movie",
        &[
            "name",
            "director",
            "actor",
            "duration",
            "trailer",
            "contentRating",
        ],
    );
    let tv_series = typed(
        TVSeries::new()
            .name("Series")
            .number_of_seasons(2)
            .number_of_episodes(20)
            .add_actor(creator.clone())
            .trailer(VideoObject::new().name("Trailer")),
        "TVSeries",
        &[
            "name",
            "numberOfSeasons",
            "numberOfEpisodes",
            "actor",
            "trailer",
        ],
    );
    assert_eq!(tv_series["actor"][0]["@type"], "Person");
    typed(
        TVEpisode::new()
            .name("Episode")
            .part_of_series(IdRef::new("https://example.com/#series"))
            .episode_number(1)
            .season_number(1)
            .actor(creator.clone())
            .duration("PT45M"),
        "TVEpisode",
        &[
            "name",
            "partOfSeries",
            "episodeNumber",
            "seasonNumber",
            "actor",
        ],
    );
    typed(
        SoftwareApplication::new()
            .name("App")
            .application_category("WebApplication")
            .operating_system("Any")
            .software_version("1.0")
            .offers(Offer::new().price(9.99).price_currency("USD"))
            .aggregate_rating(AggregateRating::new().rating_value(4.5)),
        "SoftwareApplication",
        &[
            "name",
            "applicationCategory",
            "operatingSystem",
            "softwareVersion",
            "offers",
            "aggregateRating",
        ],
    );
    typed(
        MobileApplication::new()
            .name("Mobile App")
            .application_category("MobileApplication")
            .operating_system("iOS")
            .install_url("https://example.com/install")
            .offers(Offer::new().price(0).price_currency("USD")),
        "MobileApplication",
        &[
            "name",
            "applicationCategory",
            "operatingSystem",
            "installUrl",
            "offers",
        ],
    );
    typed(
        WebApplication::new()
            .name("Web App")
            .application_category("WebApplication")
            .browser_requirements("HTML5")
            .offers(Offer::new().price(0).price_currency("USD")),
        "WebApplication",
        &[
            "name",
            "applicationCategory",
            "browserRequirements",
            "offers",
        ],
    );
    typed(
        VideoGame::new()
            .name("Game")
            .game_platform("PC")
            .play_mode("SinglePlayer")
            .genre("Strategy")
            .publisher(Organization::new().name("Publisher")),
        "VideoGame",
        &["name", "gamePlatform", "playMode", "genre", "publisher"],
    );
    typed(
        Dataset::new()
            .name("Dataset")
            .creator(creator.clone())
            .license("https://creativecommons.org/licenses/by/4.0/")
            .temporal_coverage("2020/2026")
            .spatial_coverage("Worldwide")
            .variable_measured("Price")
            .distribution("https://example.com/data.csv")
            .included_in_data_catalog(IdRef::new("https://example.com/#catalog")),
        "Dataset",
        &[
            "name",
            "creator",
            "license",
            "temporalCoverage",
            "spatialCoverage",
            "variableMeasured",
            "distribution",
            "includedInDataCatalog",
        ],
    );
    typed(
        CreativeWork::new()
            .name("Work")
            .headline("Work headline")
            .author(creator.clone())
            .publisher(Organization::new().name("Publisher"))
            .text("Content")
            .date_published("2026-01-01")
            .license("MIT"),
        "CreativeWork",
        &[
            "name",
            "headline",
            "author",
            "publisher",
            "text",
            "datePublished",
            "license",
        ],
    );
    typed(
        DigitalDocument::new()
            .name("Document")
            .encoding_format("application/pdf")
            .number_of_pages(10)
            .author(creator)
            .url("https://example.com/doc.pdf"),
        "DigitalDocument",
        &["name", "encodingFormat", "numberOfPages", "author", "url"],
    );
}

#[test]
fn try_set_and_try_push_report_serialization_errors() {
    let node = Node::new("Thing")
        .try_set("name", "ok")
        .expect("sets string")
        .try_push("tags", "a")
        .expect("pushes string");
    let value = node.to_value();
    assert_eq!(value["name"], "ok");
    assert_eq!(value["tags"][0], "a");

    let bad = std::collections::BTreeMap::from([((1u8, 2u8), 3u8)]);
    let error = Node::new("Thing")
        .try_set("bad", &bad)
        .expect_err("set must fail");
    assert!(matches!(error, laravel_seo::Error::Serialization(_)));
    let error = Node::new("Thing")
        .try_push("bad", &bad)
        .expect_err("push must fail");
    assert!(matches!(error, laravel_seo::Error::Serialization(_)));

    // Legacy set/push remain lenient and skip values that fail to serialize.
    let lenient = Node::new("Thing").set("bad", &bad).push("bad", &bad);
    assert!(lenient.get("bad").is_none());
}

#[test]
fn common_schemas_cover_speakable_terms_images_and_other_values() {
    let speakable = typed(
        SpeakableSpecification::new()
            .selector("#article")
            .selector(".intro")
            .xpath_expr("//article"),
        "SpeakableSpecification",
        &["cssSelector", "xpath"],
    );
    assert_eq!(speakable["cssSelector"][0], "#article");
    assert_eq!(speakable["cssSelector"][1], ".intro");
    assert_eq!(speakable["xpath"][0], "//article");

    let terms = typed(
        DefinedTermSet::new()
            .name("SEO topics")
            .description("Entity terms")
            .url("https://example.com/glossary")
            .term(DefinedTerm::new().name("Search engine").term_code("SEO-1"))
            .in_language("en"),
        "DefinedTermSet",
        &["name", "description", "url", "hasDefinedTerm", "inLanguage"],
    );
    assert_eq!(terms["hasDefinedTerm"][0]["@type"], "DefinedTerm");
    assert_eq!(terms["hasDefinedTerm"][0]["termCode"], "SEO-1");

    let image = typed(
        ImageObject::new()
            .url("https://example.com/image.jpg")
            .width(1200)
            .height(630)
            .caption("Caption")
            .credit_text("Photographer")
            .copyright_notice("Copyright 2026")
            .license("https://creativecommons.org/licenses/by/4.0/")
            .acquire_license_page("https://example.com/license"),
        "ImageObject",
        &[
            "url",
            "width",
            "height",
            "caption",
            "creditText",
            "copyrightNotice",
            "license",
            "acquireLicensePage",
        ],
    );
    assert_eq!(image["width"], 1200);
    assert_eq!(image["height"], 630);

    typed(
        ContactPoint::new()
            .telephone("+1")
            .contact_type("support")
            .email("a@example.com"),
        "ContactPoint",
        &["telephone", "contactType", "email"],
    );
    typed(
        MonetaryAmount::new()
            .currency("USD")
            .value(10)
            .min_value(1)
            .max_value(20)
            .unit_text("USD"),
        "MonetaryAmount",
        &["currency", "value", "minValue", "maxValue", "unitText"],
    );
    typed(
        QuantitativeValue::new()
            .value(5)
            .min_value(1)
            .max_value(10)
            .unit_code("DAY")
            .unit_text("days"),
        "QuantitativeValue",
        &["value", "minValue", "maxValue", "unitCode", "unitText"],
    );
    typed(
        AggregateRating::new()
            .rating_value(4.5)
            .best_rating(5)
            .worst_rating(1)
            .rating_count(10)
            .review_count(8),
        "AggregateRating",
        &[
            "ratingValue",
            "bestRating",
            "worstRating",
            "ratingCount",
            "reviewCount",
        ],
    );
    typed(
        InteractionCounter::new()
            .interaction_type("https://schema.org/LikeAction")
            .user_interaction_count(5)
            .like_count(5),
        "InteractionCounter",
        &["interactionType", "userInteractionCount", "likeCount"],
    );
    typed(
        DefinedTerm::new()
            .name("Term")
            .term_code("T-1")
            .description("Definition"),
        "DefinedTerm",
        &["name", "termCode", "description"],
    );
    let custom = CustomNode::new("CustomThing")
        .id("https://example.com/#custom")
        .set("name", "Custom")
        .set("customFlag", true);
    let custom_value = typed(custom, "CustomThing", &["@id", "name", "customFlag"]);
    assert_eq!(custom_value["customFlag"], true);
    assert_eq!(custom_value["@id"], "https://example.com/#custom");
}

fn finalize(config: &SeoConfig, ctx: &SeoContext, page: SeoPage) -> SeoDocument {
    SeoDocument::build(config, ctx).merge(page).finalize()
}

#[test]
fn schema_ids_deduplicate_and_merge_across_config_and_page_layers() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .organization(
            Organization::new()
                .id("https://example.com/#org")
                .name("Example")
                .url("https://example.com")
                .logo(ImageObject::new().url("/logo.png"))
                .same("https://x.com/a"),
        )
        .website(
            WebSite::new()
                .id("https://example.com/#website")
                .name("Example")
                .url("https://example.com")
                .publisher(IdRef::new("https://example.com/#org")),
        );
    let ctx = SeoContext::new("https://example.com/page");

    let page = SeoPage::new()
        .title("Page")
        .schema(
            Organization::new()
                .id("https://example.com/#org")
                .name("Example Updated")
                .description("Updated description")
                .same("https://x.com/b")
                .contact(ContactPoint::new().telephone("+98 21 0000")),
        )
        .schema(
            Node::new("Thing")
                .id("https://example.com/#specific")
                .set("name", "Base")
                .set("sameAs", "https://x.com/specific"),
        )
        .schema(
            Node::new("Organization")
                .id("https://example.com/#specific")
                .set("name", "Merged"),
        )
        .schema(Person::new().name("Duplicate"))
        .schema(Person::new().name("Duplicate"))
        .schema(Person::new().name("Distinct"))
        .graph(
            SchemaGraph::new().node(
                Node::new("WebPage")
                    .id("https://example.com/#webpage")
                    .set("name", "Page"),
            ),
        );

    let doc = finalize(&config, &ctx, page);
    let nodes = &doc.schema.finalized().nodes;

    let orgs: Vec<&Node> = nodes
        .iter()
        .filter(|node| node.id_value() == Some("https://example.com/#org"))
        .collect();
    assert_eq!(orgs.len(), 1);
    let org = orgs[0].to_value();
    assert_eq!(org["@type"], "Organization");
    assert_eq!(org["name"], "Example Updated");
    assert_eq!(org["description"], "Updated description");
    assert_eq!(org["url"], "https://example.com");
    assert_eq!(org["logo"]["@type"], "ImageObject");
    assert_eq!(org["sameAs"][0], "https://x.com/a");
    assert_eq!(org["sameAs"][1], "https://x.com/b");
    assert_eq!(org["contactPoint"][0]["@type"], "ContactPoint");

    let website = nodes
        .iter()
        .find(|node| node.id_value() == Some("https://example.com/#website"))
        .expect("website node")
        .to_value();
    assert_eq!(website["publisher"]["@id"], "https://example.com/#org");

    let specific = nodes
        .iter()
        .find(|node| node.id_value() == Some("https://example.com/#specific"))
        .expect("specific node")
        .to_value();
    assert_eq!(specific["@type"], "Organization");
    assert_eq!(specific["name"], "Merged");
    assert_eq!(specific["sameAs"], "https://x.com/specific");

    let duplicates: Vec<&Node> = nodes
        .iter()
        .filter(|node| node.primary_type() == "Person" && node.id_value().is_none())
        .collect();
    assert_eq!(
        duplicates.len(),
        2,
        "exact duplicates collapse, distinct stay"
    );
    assert!(doc.schema.schema_types().contains(&"WebPage".to_owned()));
}

#[test]
fn deep_pruning_removes_nulls_and_empty_values_at_every_depth() {
    let nested = json!({
        "keep": "value",
        "blank": "   ",
        "nil": null,
        "emptyArray": [],
        "emptyObject": {},
        "items": [null, "", "  ", {"gone": null}],
        "kept": [1, null, "", 2],
        "object": {
            "innerKeep": "ok",
            "innerEmpty": [],
        }
    });
    let page = SeoPage::new()
        .title("Pruning")
        .schema(
            Node::new("Article")
                .id("https://example.com/#pruned")
                .set("headline", "  ")
                .set("nullValue", Value::Null)
                .set("emptyArray", Vec::<String>::new())
                .set("emptyObject", Map::new())
                .set("nested", nested)
                .set("blank", Value::String(" \t ".to_owned()))
                .set("number", 42)
                .set("bool", false),
        )
        .schema(ImageObject::new().url("  ").caption("   "));

    let config = SeoConfig::new("Example").base_url("https://example.com");
    let doc = finalize(&config, &SeoContext::new("https://example.com/page"), page);

    let value = doc.json_ld().expect("json-ld value");
    assert_no_empty(&value);

    let graph = &value["@graph"];
    let article = graph
        .as_array()
        .expect("@graph array")
        .iter()
        .find(|node| node["@type"] == "Article")
        .expect("article node");
    assert!(article.get("headline").is_none());
    assert!(article.get("nullValue").is_none());
    assert!(article.get("emptyArray").is_none());
    assert!(article.get("emptyObject").is_none());
    assert!(article.get("blank").is_none());
    assert_eq!(article["number"], 42);
    assert_eq!(article["bool"], false);
    let nested = &article["nested"];
    assert_eq!(nested["keep"], "value");
    assert!(nested.get("blank").is_none());
    assert!(nested.get("nil").is_none());
    assert!(nested.get("emptyArray").is_none());
    assert!(nested.get("emptyObject").is_none());
    assert!(nested.get("items").is_none());
    assert_eq!(nested["kept"], json!([1, 2]));
    assert_eq!(nested["object"]["innerKeep"], "ok");
    assert!(nested["object"].get("innerEmpty").is_none());

    // An ImageObject with only blank fields reduces to its @type and survives.
    let image = graph
        .as_array()
        .expect("@graph array")
        .iter()
        .find(|node| node["@type"] == "ImageObject")
        .expect("image node");
    assert!(image.get("url").is_none());
    assert!(image.get("caption").is_none());

    let payload = doc.to_payload();
    assert_eq!(payload.json_ld.as_ref(), Some(&value));

    let head: Head = doc.into_head().expect("converts");
    let debug = format!("{head:?}").replace("\\\"", "\"");
    assert!(
        !debug.contains("Invalid"),
        "head contains invalid schema: {debug}"
    );
    assert!(
        !debug.contains("SchemaProblem"),
        "head has schema problems: {debug}"
    );
    assert!(debug.contains("Article"));
}

fn assert_no_empty(value: &Value) {
    match value {
        Value::Null => panic!("null value found"),
        Value::String(text) => assert!(!text.trim().is_empty(), "empty string found"),
        Value::Array(items) => {
            assert!(!items.is_empty(), "empty array found");
            for item in items {
                assert_no_empty(item);
            }
        }
        Value::Object(map) => {
            assert!(!map.is_empty(), "empty object found");
            for (key, item) in map {
                assert!(!key.trim().is_empty(), "empty key found");
                assert_no_empty(item);
            }
        }
        Value::Bool(_) | Value::Number(_) => {}
    }
}

#[test]
fn json_ld_scripts_escape_closing_script_tags() {
    let payload = "</script><script>alert(1)</script>";
    let page = SeoPage::new().title("XSS").schema(
        Article::new()
            .headline(payload)
            .description(format!("Text {payload}"))
            .set("evil", payload),
    );
    let config = SeoConfig::new("Example").base_url("https://example.com");
    let doc = finalize(&config, &SeoContext::new("https://example.com/page"), page);

    let html = doc.render_html();
    assert!(
        !html.contains("</script><script>"),
        "raw breakout in {html}"
    );
    assert!(html.contains("<script type=\"application/ld+json\">"));
    assert!(html.contains("<\\/script>"));
    assert_eq!(
        escape_json_ld(payload),
        "<\\/script><script>alert(1)<\\/script>"
    );

    let prefix = "<script type=\"application/ld+json\">";
    let start = html.find(prefix).expect("script start") + prefix.len();
    let end = html.rfind("</script>").expect("script end");
    let script_json = html[start..end].replace("<\\/", "</");
    let parsed: Value = serde_json::from_str(&script_json).expect("valid JSON-LD after unescaping");
    assert_eq!(parsed, doc.json_ld().expect("payload json-ld"));
    assert_eq!(parsed["@context"], "https://schema.org");
    assert_eq!(parsed["@graph"][0]["headline"], payload);
    assert_eq!(parsed["@graph"][0]["evil"], payload);
}

#[test]
fn linked_nodes_mode_renders_one_script_per_node() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .json_ld_mode(JsonLdMode::LinkedNodes);
    let page = SeoPage::new()
        .schema(Organization::new().name("Org"))
        .schema(WebSite::new().name("Site"));
    let doc = finalize(&config, &SeoContext::new("https://example.com/"), page);
    let html = doc.render_html();
    assert_eq!(
        html.matches("<script type=\"application/ld+json\">")
            .count(),
        2
    );

    let value = doc.json_ld().expect("linked json-ld");
    let array = value.as_array().expect("array of linked nodes");
    assert_eq!(array.len(), 2);
    assert_eq!(array[0]["@context"], "https://schema.org");
    assert_eq!(array[0]["@type"], "Organization");
    assert_eq!(array[1]["@context"], "https://schema.org");
    assert_eq!(array[1]["@type"], "WebSite");
}

#[test]
fn diagnostics_emit_serp_deprecation_advisories() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .website(
            WebSite::new()
                .name("Example")
                .url("https://example.com")
                .search_action(SearchAction::new().target("https://example.com/search?q={q}")),
        );
    let page = SeoPage::new()
        .title("Rich results")
        .description("Rich results page")
        .canonical("/rich")
        .robots([
            laravel_seo::RobotsDirective::Index,
            laravel_seo::RobotsDirective::Follow,
        ])
        .open_graph(
            laravel_seo::OpenGraph::new()
                .image(laravel_seo::OgImage::new("/rich.jpg").alt("Rich image")),
        )
        .schema(
            FAQPage::new().name("FAQ").question(
                Question::new()
                    .name("Q?")
                    .accepted_answer(Answer::new().text("A")),
            ),
        )
        .schema(Course::new().name("Course"))
        .schema(ClaimReview::new().name("Review").claim_reviewed("Claim"))
        .schema(SpecialAnnouncement::new().name("Announcement"));

    let doc = finalize(&config, &SeoContext::new("https://example.com/rich"), page);
    let audit = doc.audit();
    for code in [
        "google_deprecated_claim_review",
        "google_deprecated_special_announcement",
        "google_deprecated_faq_page",
        "google_deprecated_course",
        "google_deprecated_search_action",
    ] {
        let diagnostic = audit
            .find(code)
            .unwrap_or_else(|| panic!("missing {code} in {:?}", audit));
        assert_eq!(diagnostic.severity, Severity::Info);
        assert!(diagnostic.message.contains("AEO"));
        assert!(diagnostic.message.contains("LLM"));
    }

    let plain = finalize(
        &SeoConfig::new("Example").base_url("https://example.com"),
        &SeoContext::new("https://example.com/plain"),
        SeoPage::new()
            .title("Plain")
            .description("Plain page")
            .canonical("/plain")
            .robots([laravel_seo::RobotsDirective::Index])
            .open_graph(
                laravel_seo::OpenGraph::new().image(laravel_seo::OgImage::new("/p.jpg").alt("P")),
            )
            .schema(Article::new().headline("Plain article")),
    );
    let plain_audit = plain.audit();
    assert!(
        plain_audit
            .diagnostics()
            .iter()
            .all(|diagnostic| !diagnostic.code.starts_with("google_deprecated_"))
    );
}

#[test]
fn into_head_accepts_a_complex_graph_without_schema_problems() {
    let config = SeoConfig::new("Example")
        .base_url("https://example.com")
        .organization(
            Organization::new()
                .id("https://example.com/#org")
                .name("Example")
                .url("https://example.com")
                .logo(ImageObject::new().url("/logo.png"))
                .same("https://x.com/example"),
        )
        .website(
            WebSite::new()
                .id("https://example.com/#website")
                .name("Example")
                .url("https://example.com")
                .publisher(IdRef::new("https://example.com/#org")),
        );
    let page = SeoPage::new()
        .title("Complex graph")
        .description("Complex JSON-LD graph")
        .canonical("/complex")
        .schema(
            Article::new()
                .id("https://example.com/complex#article")
                .headline("Complex article")
                .author(
                    Person::new()
                        .id("https://example.com/#author")
                        .name("Alice")
                        .url("https://example.com/about")
                        .same("https://x.com/alice"),
                )
                .publisher(IdRef::new("https://example.com/#org"))
                .image(
                    ImageObject::new()
                        .url("https://example.com/hero.jpg")
                        .width(1200)
                        .height(630)
                        .caption("Hero"),
                )
                .date_published("2026-01-01T00:00:00Z")
                .set("emptyShouldPrune", Value::Null),
        )
        .schema(
            BreadcrumbList::new()
                .id("https://example.com/complex#breadcrumb")
                .item(
                    ListItem::new()
                        .position(1)
                        .name("Home")
                        .item("https://example.com/"),
                )
                .item(
                    ListItem::new()
                        .position(2)
                        .name("Complex")
                        .item("https://example.com/complex"),
                ),
        )
        .schema(
            FAQPage::new()
                .id("https://example.com/complex#faq")
                .question(
                    Question::new()
                        .name("Is it valid?")
                        .accepted_answer(Answer::new().text("Yes.")),
                ),
        );

    let doc = finalize(
        &config,
        &SeoContext::new("https://example.com/complex"),
        page,
    );
    let head: Head = doc.into_head().expect("converts to head");
    let debug = format!("{head:?}").replace("\\\"", "\"");
    assert!(
        !debug.contains("Invalid"),
        "head contains invalid schema: {debug}"
    );
    assert!(
        !debug.contains("SchemaProblem"),
        "head has schema problems: {debug}"
    );
    for expected in [
        "\"@type\":\"Organization\"",
        "\"@type\":\"WebSite\"",
        "\"@type\":\"Article\"",
        "\"@type\":\"Person\"",
        "\"@type\":\"BreadcrumbList\"",
        "\"@type\":\"FAQPage\"",
    ] {
        assert!(debug.contains(expected), "missing {expected} in {debug}");
    }
    assert!(!debug.contains("emptyShouldPrune"));
    assert!(debug.contains("@context"));

    // The HTML renderer emits the unified @graph for the same document.
    let html = doc.render_html();
    let parsed: Value = serde_json::from_str(
        html.split("<script type=\"application/ld+json\">")
            .nth(1)
            .and_then(|rest| rest.rsplit_once("</script>"))
            .map(|(json, _)| json)
            .expect("script block"),
    )
    .expect("valid graph JSON");
    assert_eq!(parsed["@graph"].as_array().map(Vec::len), Some(5));
    assert_no_empty(&parsed);
}
