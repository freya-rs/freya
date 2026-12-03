use std::{
    borrow::Cow,
    fmt,
    hash::{
        Hash,
        Hasher,
    },
};

use freya_engine::prelude::VariationCoordinate;

/// A value for an OpenType variable font axis, such as `("wght", 650.)` for weight.
///
/// ```
/// # use freya_core::prelude::*;
/// label().font_variation(("wght", 650.)).text("Hello");
/// ```
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "FontVariationData"))]
#[derive(Debug, Clone, PartialEq)]
pub struct FontVariation {
    tag: Cow<'static, str>,
    value: f32,
}

impl FontVariation {
    /// Create a variation from a four-character printable ASCII tag and a finite value.
    pub fn new(
        tag: impl Into<Cow<'static, str>>,
        value: f32,
    ) -> Result<Self, InvalidFontVariation> {
        let tag = tag.into();
        if tag.len() != 4 || !tag.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
            return Err(InvalidFontVariation::Tag);
        }
        if !value.is_finite() {
            return Err(InvalidFontVariation::Value);
        }
        let value = if value == 0. { 0. } else { value };
        Ok(Self { tag, value })
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub(crate) fn coordinate(&self) -> VariationCoordinate {
        let bytes = self.tag.as_bytes();
        VariationCoordinate {
            axis: u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).into(),
            value: self.value,
        }
    }
}

impl Eq for FontVariation {}

impl Hash for FontVariation {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.tag.hash(state);
        self.value.to_bits().hash(state);
    }
}

impl<T: Into<Cow<'static, str>>> TryFrom<(T, f32)> for FontVariation {
    type Error = InvalidFontVariation;

    fn try_from((tag, value): (T, f32)) -> Result<Self, Self::Error> {
        Self::new(tag, value)
    }
}

#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct FontVariationData {
    tag: String,
    value: f32,
}

#[cfg(feature = "serde")]
impl TryFrom<FontVariationData> for FontVariation {
    type Error = InvalidFontVariation;

    fn try_from(data: FontVariationData) -> Result<Self, Self::Error> {
        Self::new(data.tag, data.value)
    }
}

/// An error returned by [`FontVariation::new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidFontVariation {
    /// The tag is not four printable ASCII characters.
    Tag,
    /// The value is not finite.
    Value,
}

impl fmt::Display for InvalidFontVariation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tag => {
                formatter.write_str("font axis tag must be four printable ASCII characters")
            }
            Self::Value => formatter.write_str("font axis value must be finite"),
        }
    }
}

impl std::error::Error for InvalidFontVariation {}
