//! Typed JSON-LD `@graph` engine.
//!
//! Every typed builder in the submodules converts into a generic [`Node`]. A
//! [`SchemaGraph`] collects nodes, merges nodes that share an `@id`, collapses
//! exact duplicates, and deeply prunes nulls and empty values before rendering.
//! The output integrates with `render_html()`, `SeoPayload`, and
//! `laravel::head::Head`.

use indexmap::IndexMap;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

pub mod commerce;
pub mod common;
pub mod editorial;
pub mod events_jobs;
pub mod food_howto;
pub mod media;
pub mod pages;
pub mod places;

pub use commerce::*;
pub use common::*;
pub use editorial::*;
pub use events_jobs::*;
pub use food_howto::*;
pub use media::*;
pub use pages::*;
pub use places::*;

/// The schema.org context URL.
pub const SCHEMA_CONTEXT: &str = "https://schema.org";

/// How a [`SchemaGraph`] renders its script blocks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum JsonLdMode {
    /// One `<script>` containing `{"@context":"https://schema.org","@graph":[...]}`.
    #[default]
    UnifiedGraph,
    /// One `<script>` per node, each with its own `@context`.
    LinkedNodes,
}

/// A custom schema.org node with an arbitrary `@type`.
pub type CustomNode = Node;

/// A `{"@id": "..."}` reference used to cross-link entities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IdRef {
    /// The referenced identifier.
    #[serde(rename = "@id")]
    pub id: String,
}

impl IdRef {
    /// Creates a reference to `id`.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into().trim().to_owned(),
        }
    }
}

impl From<IdRef> for Node {
    fn from(value: IdRef) -> Self {
        let mut node = Node::default();
        if !value.id.is_empty() {
            node.id = Some(value.id);
        }
        node
    }
}

/// A schema node: a schema.org `@type`, an optional `@id`, and properties.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    types: Vec<String>,
    id: Option<String>,
    properties: IndexMap<String, Value>,
}

impl Node {
    /// Creates a node with the given schema.org `@type`.
    pub fn new(type_name: impl Into<String>) -> Self {
        let type_name = type_name.into().trim().to_owned();
        Self {
            types: if type_name.is_empty() {
                Vec::new()
            } else {
                vec![type_name]
            },
            id: None,
            properties: IndexMap::new(),
        }
    }

    /// Sets the `@id` used for cross-linking and deduplication.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        let id = id.into().trim().to_owned();
        self.id = if id.is_empty() { None } else { Some(id) };
        self
    }

    /// Adds an additional `@type` to this node.
    pub fn type_name(mut self, type_name: impl Into<String>) -> Self {
        let type_name = type_name.into().trim().to_owned();
        if !type_name.is_empty() && !self.types.contains(&type_name) {
            self.types.push(type_name);
        }
        self
    }

    /// Replaces the node's `@type` with the given type.
    pub fn set_type(mut self, type_name: impl Into<String>) -> Self {
        let type_name = type_name.into().trim().to_owned();
        self.types = if type_name.is_empty() {
            Vec::new()
        } else {
            vec![type_name]
        };
        self
    }

    /// Sets a property, serializing `value` to JSON. `@id` and `@type` are
    /// handled specially; all other keys become JSON-LD properties.
    ///
    /// Serialization failures are logged and skipped. Use [`try_set`](Self::try_set)
    /// for a typed error.
    pub fn set(mut self, key: impl Into<String>, value: impl Serialize) -> Self {
        let key = key.into().trim().to_owned();
        if key.is_empty() {
            return self;
        }
        match serde_json::to_value(value) {
            Ok(value) => {
                self.assign_value(key, value);
                self
            }
            Err(error) => {
                tracing::warn!(%error, key = %key, "schema value could not be serialized; skipping");
                self
            }
        }
    }

    /// Fallible [`set`](Self::set): returns [`Error::Serialization`](crate::Error::Serialization)
    /// when `value` cannot be serialized to JSON.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Serialization`] when `value` fails to serialize.
    pub fn try_set(
        mut self,
        key: impl Into<String>,
        value: impl Serialize,
    ) -> crate::error::Result<Self> {
        let key = key.into().trim().to_owned();
        let value = serde_json::to_value(value)
            .map_err(|error| crate::Error::Serialization(error.to_string()))?;
        if !key.is_empty() {
            self.assign_value(key, value);
        }
        Ok(self)
    }

    /// Appends a value to an array property.
    ///
    /// Serialization failures are logged and skipped. Use
    /// [`try_push`](Self::try_push) for a typed error.
    pub fn push(self, key: impl Into<String>, value: impl Serialize) -> Self {
        let key = key.into().trim().to_owned();
        match serde_json::to_value(value) {
            Ok(value) => self.push_value(key, value),
            Err(error) => {
                tracing::warn!(%error, key = %key, "schema value could not be serialized; skipping");
                self
            }
        }
    }

    /// Fallible [`push`](Self::push): returns
    /// [`Error::Serialization`](crate::Error::Serialization) when `value` cannot
    /// be serialized to JSON.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Serialization`] when `value` fails to serialize.
    pub fn try_push(
        self,
        key: impl Into<String>,
        value: impl Serialize,
    ) -> crate::error::Result<Self> {
        let key = key.into().trim().to_owned();
        let value = serde_json::to_value(value)
            .map_err(|error| crate::Error::Serialization(error.to_string()))?;
        Ok(self.push_value(key, value))
    }

    fn push_value(mut self, key: String, value: Value) -> Self {
        match key.as_str() {
            "@id" => {
                if let Value::String(id) = value {
                    let id = id.trim().to_owned();
                    self.id = if id.is_empty() { None } else { Some(id) };
                }
            }
            "@type" => self.apply_types(value),
            _ if key.is_empty() => {}
            _ => match self.properties.get_mut(&key) {
                Some(Value::Array(items)) => items.push(value),
                Some(existing) => {
                    let previous = existing.clone();
                    *existing = Value::Array(vec![previous, value]);
                }
                None => {
                    self.properties.insert(key, Value::Array(vec![value]));
                }
            },
        }
        self
    }

    fn assign_value(&mut self, key: String, value: Value) {
        if key.is_empty() {
            return;
        }
        match key.as_str() {
            "@id" => {
                if let Value::String(id) = value {
                    let id = id.trim().to_owned();
                    self.id = if id.is_empty() { None } else { Some(id) };
                }
            }
            "@type" => self.apply_types(value),
            _ => {
                self.properties.insert(key, value);
            }
        }
    }

    fn apply_types(&mut self, value: Value) {
        match value {
            Value::String(type_name) => {
                let type_name = type_name.trim().to_owned();
                if !type_name.is_empty() && !self.types.contains(&type_name) {
                    self.types.push(type_name);
                }
            }
            Value::Array(items) => {
                for item in items {
                    if let Value::String(type_name) = item {
                        let type_name = type_name.trim().to_owned();
                        if !type_name.is_empty() && !self.types.contains(&type_name) {
                            self.types.push(type_name);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Reads a property value.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.properties.get(key)
    }

    /// The node's type names.
    pub fn types(&self) -> &[String] {
        &self.types
    }

    /// The primary `@type`, or an empty string for a reference-only node.
    pub fn primary_type(&self) -> &str {
        self.types.first().map(String::as_str).unwrap_or("")
    }

    /// The `@id`, when set.
    pub fn id_value(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Merges a higher layer's node into this one. Later properties override
    /// scalars and extend objects and arrays; types are unioned and the more
    /// specific type wins over `Thing`.
    pub fn merge(&mut self, higher: Node) {
        for type_name in higher.types {
            if !self.types.contains(&type_name) {
                self.types.push(type_name);
            }
        }
        if self.types.len() > 1 {
            self.types.retain(|type_name| type_name != "Thing");
        }
        if higher.id.is_some() {
            self.id = higher.id;
        }
        for (key, value) in higher.properties {
            if let Some(existing) = self.properties.get(&key).cloned() {
                self.properties.insert(key, merge_values(existing, value));
            } else {
                self.properties.insert(key, value);
            }
        }
    }

    /// Serializes the node to a deeply pruned JSON value.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        if self.types.len() == 1 {
            map.insert("@type".to_owned(), Value::String(self.types[0].clone()));
        } else if self.types.len() > 1 {
            map.insert(
                "@type".to_owned(),
                Value::Array(self.types.iter().cloned().map(Value::String).collect()),
            );
        }
        if let Some(id) = self
            .id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        {
            map.insert("@id".to_owned(), Value::String(id.to_owned()));
        }
        for (key, value) in &self.properties {
            let key = key.trim();
            if key.is_empty() || key == "@type" || key == "@id" {
                continue;
            }
            if let Some(value) = prune_value(value.clone()) {
                map.insert(key.to_owned(), value);
            }
        }
        Value::Object(map)
    }

    fn canonical_json(&self) -> String {
        match serde_json::to_string(&self.to_value()) {
            Ok(json) => json,
            Err(error) => {
                tracing::warn!(%error, "schema node could not be canonicalized");
                String::new()
            }
        }
    }
}

impl Serialize for Node {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

/// A typed JSON-LD value that can describe its schema.org type.
pub trait SchemaNode {
    /// The primary schema.org type, such as `Article`.
    fn schema_type(&self) -> &str;

    /// Converts this value into a generic graph [`Node`].
    fn into_node(self) -> Node;
}

impl SchemaNode for Node {
    fn schema_type(&self) -> &str {
        self.primary_type()
    }

    fn into_node(self) -> Node {
        self
    }
}

/// Recursively removes nulls, empty or whitespace-only strings, empty arrays,
/// and empty objects. Returns `None` when the value itself is empty.
pub fn prune_value(value: Value) -> Option<Value> {
    match value {
        Value::Null => None,
        Value::String(text) => {
            if text.trim().is_empty() {
                None
            } else {
                Some(Value::String(text))
            }
        }
        Value::Array(items) => {
            let pruned: Vec<Value> = items.into_iter().filter_map(prune_value).collect();
            if pruned.is_empty() {
                None
            } else {
                Some(Value::Array(pruned))
            }
        }
        Value::Object(properties) => {
            let mut pruned = Map::new();
            for (key, value) in properties {
                if key.trim().is_empty() {
                    continue;
                }
                if let Some(value) = prune_value(value) {
                    pruned.insert(key, value);
                }
            }
            if pruned.is_empty() {
                None
            } else {
                Some(Value::Object(pruned))
            }
        }
        scalar @ (Value::Bool(_) | Value::Number(_)) => Some(scalar),
    }
}

/// Serializes JSON-LD for embedding inside `<script>` by escaping `</` as
/// `<\/`, which is valid JSON and prevents `</script>` breakout.
pub fn escape_json_ld(json: &str) -> String {
    json.replace("</", "<\\/")
}

fn merge_values(base: Value, higher: Value) -> Value {
    match (base, higher) {
        (Value::Object(mut left), Value::Object(right)) => {
            for (key, value) in right {
                if let Some(existing) = left.remove(&key) {
                    left.insert(key, merge_values(existing, value));
                } else {
                    left.insert(key, value);
                }
            }
            Value::Object(left)
        }
        (Value::Array(mut left), Value::Array(right)) => {
            for item in right {
                if !left.contains(&item) {
                    left.push(item);
                }
            }
            Value::Array(left)
        }
        (_, higher) => higher,
    }
}

/// A deduplicated collection of JSON-LD nodes.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SchemaGraph {
    /// Nodes in insertion order. `@id` duplicates merge during
    /// [`finalized`](Self::finalized).
    pub nodes: Vec<Node>,
}

impl SchemaGraph {
    /// Creates an empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a node.
    pub fn push(&mut self, node: impl Into<Node>) {
        self.nodes.push(node.into());
    }

    /// Appends a node and returns `self`.
    pub fn node(mut self, node: impl Into<Node>) -> Self {
        self.push(node);
        self
    }

    /// Appends every node from another graph.
    pub fn extend(&mut self, other: SchemaGraph) {
        self.nodes.extend(other.nodes);
    }

    /// Returns whether the graph has no nodes.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns the number of nodes before finalization.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the raw nodes.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Deduplicates and merges nodes: nodes sharing an `@id` become one node
    /// with later properties overriding or extending earlier ones; nodes
    /// without an `@id` are deduplicated by exact canonical JSON equality.
    /// Reference-only nodes are merged into their typed target or dropped.
    pub fn finalized(&self) -> SchemaGraph {
        let mut result: Vec<Node> = Vec::new();
        let mut id_index: IndexMap<String, usize> = IndexMap::new();
        let mut json_index: IndexMap<String, usize> = IndexMap::new();

        for node in &self.nodes {
            let node = node.clone();
            if let Some(id) = node.id.clone().filter(|id| !id.trim().is_empty()) {
                if let Some(&position) = id_index.get(&id) {
                    result[position].merge(node);
                } else {
                    id_index.insert(id, result.len());
                    result.push(node);
                }
            } else {
                let canonical = node.canonical_json();
                if let Some(&position) = json_index.get(&canonical) {
                    let mut merged = result[position].clone();
                    merged.merge(node);
                    result[position] = merged;
                } else {
                    json_index.insert(canonical, result.len());
                    result.push(node);
                }
            }
        }

        // A node may have merged in an @id that duplicates another node added
        // later without an @id; collapse once more by @id.
        let mut collapsed: Vec<Node> = Vec::new();
        let mut collapsed_ids: IndexMap<String, usize> = IndexMap::new();
        for node in result {
            if let Some(id) = node.id.clone().filter(|id| !id.trim().is_empty()) {
                if let Some(&position) = collapsed_ids.get(&id) {
                    collapsed[position].merge(node);
                    continue;
                }
                collapsed_ids.insert(id, collapsed.len());
            }
            collapsed.push(node);
        }

        collapsed.retain(|node| !node.types.is_empty() && has_values(node));
        SchemaGraph { nodes: collapsed }
    }

    /// The final canonical `@type` names present in the graph.
    pub fn schema_types(&self) -> Vec<String> {
        let mut types: Vec<String> = Vec::new();
        for node in &self.finalized().nodes {
            for type_name in node.types() {
                if !types.contains(type_name) {
                    types.push(type_name.clone());
                }
            }
        }
        types
    }

    /// Returns the pruned JSON value for the configured mode, or `None` when
    /// the graph is empty.
    pub fn to_json_value(&self, mode: JsonLdMode) -> Option<Value> {
        let finalized = self.finalized();
        let values: Vec<Value> = finalized
            .nodes
            .iter()
            .map(Node::to_value)
            .filter(|value| !value.as_object().is_some_and(Map::is_empty))
            .collect();
        if values.is_empty() {
            return None;
        }

        match mode {
            JsonLdMode::UnifiedGraph => {
                let mut root = Map::new();
                root.insert(
                    "@context".to_owned(),
                    Value::String(SCHEMA_CONTEXT.to_owned()),
                );
                root.insert("@graph".to_owned(), Value::Array(values));
                Some(Value::Object(root))
            }
            JsonLdMode::LinkedNodes => {
                Some(Value::Array(values.into_iter().map(with_context).collect()))
            }
        }
    }

    /// Renders `<script type="application/ld+json">` blocks with `</` escaped.
    pub fn render_scripts(&self, mode: JsonLdMode) -> Vec<String> {
        let finalized = self.finalized();
        let values: Vec<Value> = finalized
            .nodes
            .iter()
            .map(Node::to_value)
            .filter(|value| !value.as_object().is_some_and(Map::is_empty))
            .collect();
        if values.is_empty() {
            return Vec::new();
        }

        let chunks: Vec<Value> = match mode {
            JsonLdMode::UnifiedGraph => {
                let mut root = Map::new();
                root.insert(
                    "@context".to_owned(),
                    Value::String(SCHEMA_CONTEXT.to_owned()),
                );
                root.insert("@graph".to_owned(), Value::Array(values));
                vec![Value::Object(root)]
            }
            JsonLdMode::LinkedNodes => values.into_iter().map(with_context).collect(),
        };

        chunks
            .into_iter()
            .map(|chunk| {
                let json = serde_json::to_string(&chunk).unwrap_or_else(|error| {
                    tracing::warn!(%error, "JSON-LD chunk could not be serialized");
                    "{}".to_owned()
                });
                format!(
                    "<script type=\"application/ld+json\">{}</script>",
                    escape_json_ld(&json)
                )
            })
            .collect()
    }

    /// Typed schema entries ready for `laravel::head::Head::schema`.
    pub fn schema_entries(&self) -> Vec<JsonLdSchema> {
        self.finalized()
            .nodes
            .into_iter()
            .filter(|node| !node.primary_type().trim().is_empty())
            .map(JsonLdSchema::new)
            .collect()
    }
}

fn with_context(value: Value) -> Value {
    match value {
        Value::Object(mut map) => {
            map.insert(
                "@context".to_owned(),
                Value::String(SCHEMA_CONTEXT.to_owned()),
            );
            Value::Object(map)
        }
        other => other,
    }
}

fn has_values(node: &Node) -> bool {
    node.to_value()
        .as_object()
        .is_some_and(|map| !map.is_empty())
}

/// A single graph node adapted to `laravel::head::schema::Schema`.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonLdSchema {
    node: Node,
}

impl JsonLdSchema {
    /// Wraps a node or typed builder.
    pub fn new(node: impl Into<Node>) -> Self {
        Self { node: node.into() }
    }

    /// The wrapped node.
    pub fn node(&self) -> &Node {
        &self.node
    }
}

impl From<JsonLdSchema> for Node {
    fn from(value: JsonLdSchema) -> Self {
        value.node
    }
}

impl Serialize for JsonLdSchema {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.node.serialize(serializer)
    }
}

impl laravel::head::schema::Schema for JsonLdSchema {
    fn schema_type(&self) -> &str {
        self.node.primary_type()
    }
}

/// Defines a typed schema builder wrapping a [`Node`].
macro_rules! schema_object {
    (
        $(#[$meta:meta])*
        $name:ident => $kind:literal
        $(, fields { $($method:ident => $key:literal),* $(,)? })?
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name(pub(crate) crate::schema::Node);

        impl $name {
            #[doc = concat!("Creates an empty `", $kind, "` schema.")]
            pub fn new() -> Self {
                Self(crate::schema::Node::new($kind))
            }

            /// Sets the `@id` identifier used for cross-linking and deduplication.
            pub fn id(self, id: impl Into<String>) -> Self {
                Self(self.0.id(id))
            }

            /// Sets any additional JSON-LD property.
            pub fn set(self, key: impl Into<String>, value: impl serde::Serialize) -> Self {
                Self(self.0.set(key, value))
            }

            /// Appends a value to an array property.
            pub fn push(self, key: impl Into<String>, value: impl serde::Serialize) -> Self {
                let Self(node) = self;
                Self(node.push(key, value))
            }

            /// Converts this value into a generic graph node.
            pub fn into_node(self) -> crate::schema::Node {
                self.0
            }

            $($(
                #[doc = concat!("Sets `", $key, "`.")]
                pub fn $method(self, value: impl serde::Serialize) -> Self {
                    Self(self.0.set($key, value))
                }
            )*)?
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl From<$name> for crate::schema::Node {
            fn from(value: $name) -> crate::schema::Node {
                value.0
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
                self.0.serialize(serializer)
            }
        }

        impl crate::schema::SchemaNode for $name {
            fn schema_type(&self) -> &str {
                $kind
            }

            fn into_node(self) -> crate::schema::Node {
                self.0
            }
        }
    };
}
pub(crate) use schema_object;

/// Defines a string-valued schema enum without a custom variant.
macro_rules! schema_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($(#[$vmeta:meta])* $variant:ident => $value:literal),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)*
        }

        impl $name {
            /// Returns the schema.org enum value.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value,)*
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }
    };
}
pub(crate) use schema_enum;

/// Defines a string-valued schema enum with a `Custom(String)` variant.
macro_rules! custom_schema_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($(#[$vmeta:meta])* $variant:ident => $value:literal),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)*
            /// Any other schema.org value, written as given.
            Custom(String),
        }

        impl $name {
            /// Returns the schema.org value.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $value,)*
                    Self::Custom(value) => value,
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self::Custom(value.to_owned())
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self::Custom(value)
            }
        }
    };
}
pub(crate) use custom_schema_enum;
