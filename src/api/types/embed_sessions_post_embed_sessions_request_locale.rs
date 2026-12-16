pub use crate::prelude::*;

/// The language the embed opens in. Defaults to the customer's browser.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostEmbedSessionsRequestLocale {
    Ar,
    En,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostEmbedSessionsRequestLocale {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ar => serializer.serialize_str("ar"),
            Self::En => serializer.serialize_str("en"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostEmbedSessionsRequestLocale {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ar" => Ok(Self::Ar),
            "en" => Ok(Self::En),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostEmbedSessionsRequestLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ar => write!(f, "ar"),
            Self::En => write!(f, "en"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
