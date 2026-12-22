use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jiff::{Timestamp, tz::TimeZone};
use kuotes_database::{Patch, Quote, Reference};
use serde::{Deserialize, Deserializer};

use crate::Failure;

pub(super) fn reference(record: &Quote) -> String {
    let value = serde_json::json!([record.quote, record.author]);
    URL_SAFE_NO_PAD.encode(value.to_string())
}

pub(super) fn parse_reference(value: &str) -> Result<Reference, Failure> {
    let bytes = URL_SAFE_NO_PAD
        .decode(value)
        .map_err(|_| Failure::Missing)?;
    serde_json::from_slice(&bytes)
        .ok()
        // PostgreSQL refuses the null character, and no stored quote has one.
        .filter(|(quote, author): &Reference| !quote.contains('\0') && !author.contains('\0'))
        .ok_or(Failure::Missing)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Edit {
    #[serde(default, deserialize_with = "present")]
    quote: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    author: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    notes: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    category: Option<Option<String>>,
}

fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

fn required(value: Option<String>, label: &'static str, limit: usize) -> Result<String, Failure> {
    value
        .filter(|text| !text.trim().is_empty() && !text.contains('\0') && text.len() <= limit)
        .ok_or(Failure::Invalid(label))
}

impl Edit {
    pub(super) fn validate(&self, categories: &[String]) -> Result<(), Failure> {
        if let Some(value) = &self.quote {
            required(value.clone(), "quote must contain 1 to 2048 bytes", 2048)?;
        }
        if let Some(value) = &self.author {
            required(value.clone(), "author must contain 1 to 256 bytes", 256)?;
        }
        if self
            .notes
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|notes| notes.len() > 8192 || notes.contains('\0'))
        {
            return Err(Failure::Invalid("notes must contain at most 8192 bytes"));
        }
        if self
            .category
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|category| !categories.contains(category))
        {
            return Err(Failure::Invalid(
                "category is not one of the configured choices",
            ));
        }
        Ok(())
    }

    pub(super) fn create(self) -> Result<Quote, Failure> {
        Ok(Quote {
            quote: self
                .quote
                .flatten()
                .ok_or(Failure::Invalid("quote is required"))?,
            author: self
                .author
                .flatten()
                .ok_or(Failure::Invalid("author is required"))?,
            notes: self.notes.flatten(),
            category: self.category.flatten(),
            date_added: Timestamp::now().to_zoned(TimeZone::UTC).date().to_string(),
        })
    }
}

impl From<Edit> for Patch {
    fn from(edit: Edit) -> Self {
        Self {
            quote: edit.quote.flatten(),
            author: edit.author.flatten(),
            notes: edit.notes,
            category: edit.category,
        }
    }
}
