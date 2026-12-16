pub use crate::prelude::*;

/// What the session was opened for.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EmbedSessionPlatform {
    Web,
    Webview,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EmbedSessionPlatform {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Web => serializer.serialize_str("web"),
            Self::Webview => serializer.serialize_str("webview"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EmbedSessionPlatform {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "web" => Ok(Self::Web),
            "webview" => Ok(Self::Webview),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EmbedSessionPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Web => write!(f, "web"),
            Self::Webview => write!(f, "webview"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
