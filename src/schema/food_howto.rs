//! Recipe and HowTo schemas with ISO-8601 durations, steps, sections,
//! ingredients, tools, supplies, and nutrition information.

use super::Node;
use super::{custom_schema_enum, schema_object};

schema_object! {
    /// Nutrition facts (`NutritionInformation`).
    NutritionInformation => "NutritionInformation",
    fields {
        calories => "calories",
        carbohydrate_content => "carbohydrateContent",
        cholesterol_content => "cholesterolContent",
        fat_content => "fatContent",
        fiber_content => "fiberContent",
        protein_content => "proteinContent",
        saturated_fat_content => "saturatedFatContent",
        serving_size => "servingSize",
        sodium_content => "sodiumContent",
        sugar_content => "sugarContent",
        trans_fat_content => "transFatContent",
        unsaturated_fat_content => "unsaturatedFatContent",
    }
}

custom_schema_enum! {
    /// A dietary suitability value (`RestrictedDiet`).
    RestrictedDiet {
        /// `DiabeticDiet`.
        Diabetic => "DiabeticDiet",
        /// `GlutenFreeDiet`.
        GlutenFree => "GlutenFreeDiet",
        /// `HalalDiet`.
        Halal => "HalalDiet",
        /// `HinduDiet`.
        Hindu => "HinduDiet",
        /// `KosherDiet`.
        Kosher => "KosherDiet",
        /// `LowCalorieDiet`.
        LowCalorie => "LowCalorieDiet",
        /// `LowFatDiet`.
        LowFat => "LowFatDiet",
        /// `LowLactoseDiet`.
        LowLactose => "LowLactoseDiet",
        /// `LowSaltDiet`.
        LowSalt => "LowSaltDiet",
        /// `VeganDiet`.
        Vegan => "VeganDiet",
        /// `VegetarianDiet`.
        Vegetarian => "VegetarianDiet",
    }
}

schema_object! {
    /// A recipe (`Recipe`).
    Recipe => "Recipe",
    fields {
        name => "name",
        description => "description",
        image => "image",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        prep_time => "prepTime",
        cook_time => "cookTime",
        total_time => "totalTime",
        recipe_yield => "recipeYield",
        recipe_category => "recipeCategory",
        recipe_cuisine => "recipeCuisine",
        recipe_ingredient => "recipeIngredient",
        recipe_instructions => "recipeInstructions",
        nutrition => "nutrition",
        suitable_for_diet => "suitableForDiet",
        restricted_diet => "suitableForDiet",
        video => "video",
        keywords => "keywords",
        url => "url",
        main_entity_of_page => "mainEntityOfPage",
        aggregate_rating => "aggregateRating",
        review => "review",
        in_language => "inLanguage",
        estimated_cost => "estimatedCost",
        tool => "tool",
        supply => "supply",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
    }
}

schema_object! {
    /// A how-to guide (`HowTo`).
    HowTo => "HowTo",
    fields {
        name => "name",
        description => "description",
        image => "image",
        author => "author",
        publisher => "publisher",
        date_published => "datePublished",
        date_modified => "dateModified",
        total_time => "totalTime",
        estimated_cost => "estimatedCost",
        supply => "supply",
        tool => "tool",
        step => "step",
        yield_amount => "yield",
        url => "url",
        in_language => "inLanguage",
        keywords => "keywords",
        is_accessible_for_free => "isAccessibleForFree",
        speakable => "speakable",
    }
}

schema_object! {
    /// A step in a how-to guide (`HowToStep`).
    HowToStep => "HowToStep",
    fields {
        name => "name",
        text => "text",
        url => "url",
        image => "image",
        position => "position",
        tool => "tool",
        supply => "supply",
    }
}

schema_object! {
    /// A section of steps (`HowToSection`).
    HowToSection => "HowToSection",
    fields {
        name => "name",
        item_list_element => "itemListElement",
        step => "itemListElement",
        position => "position",
        url => "url",
        image => "image",
    }
}

schema_object! {
    /// A tool needed for a how-to (`HowToTool`).
    HowToTool => "HowToTool",
    fields {
        name => "name",
        url => "url",
        image => "image",
        required_quantity => "requiredQuantity",
    }
}

schema_object! {
    /// A supply needed for a how-to (`HowToSupply`).
    HowToSupply => "HowToSupply",
    fields {
        name => "name",
        estimated_cost => "estimatedCost",
        required_quantity => "requiredQuantity",
        url => "url",
        image => "image",
    }
}

impl Recipe {
    /// Appends an ingredient to `recipeIngredient`.
    pub fn ingredient(self, ingredient: impl Into<String>) -> Self {
        let Self(node) = self;
        let ingredient: String = ingredient.into();
        Self(node.push("recipeIngredient", ingredient))
    }

    /// Appends a step or section to `recipeInstructions`.
    pub fn instruction(self, instruction: impl Into<Node>) -> Self {
        let Self(node) = self;
        let instruction: Node = instruction.into();
        Self(node.push("recipeInstructions", instruction))
    }

    /// Appends a category to `recipeCategory`.
    pub fn category(self, category: impl Into<String>) -> Self {
        let Self(node) = self;
        let category: String = category.into();
        Self(node.push("recipeCategory", category))
    }

    /// Appends a cuisine to `recipeCuisine`.
    pub fn cuisine(self, cuisine: impl Into<String>) -> Self {
        let Self(node) = self;
        let cuisine: String = cuisine.into();
        Self(node.push("recipeCuisine", cuisine))
    }

    /// Sets the dietary suitability (`suitableForDiet`).
    pub fn diet(self, diet: RestrictedDiet) -> Self {
        Self(self.0.set("suitableForDiet", diet))
    }

    /// Sets the nutrition information.
    pub fn nutrition_info(self, nutrition: NutritionInformation) -> Self {
        Self(self.0.set("nutrition", nutrition))
    }
}

impl HowTo {
    /// Appends a step or section to `step`.
    pub fn add_step(self, step: impl Into<Node>) -> Self {
        let Self(node) = self;
        let step: Node = step.into();
        Self(node.push("step", step))
    }

    /// Appends a tool to `tool`.
    pub fn add_tool(self, tool: HowToTool) -> Self {
        let Self(node) = self;
        Self(node.push("tool", tool))
    }

    /// Appends a supply to `supply`.
    pub fn add_supply(self, supply: HowToSupply) -> Self {
        let Self(node) = self;
        Self(node.push("supply", supply))
    }
}

impl HowToSection {
    /// Appends a step to `itemListElement`.
    pub fn add_step(self, step: HowToStep) -> Self {
        let Self(node) = self;
        Self(node.push("itemListElement", step))
    }
}
