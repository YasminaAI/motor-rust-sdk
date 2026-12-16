pub use crate::prelude::*;

/// Where the session will run. `web` for an iframe, `webview` for a mobile app. There is no default: each one requires a different field below.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PostEmbedSessionsRequestPlatform {
    Web,
    Webview,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PostEmbedSessionsRequestPlatform {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Web => serializer.serialize_str("web"),
            Self::Webview => serializer.serialize_str("webview"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PostEmbedSessionsRequestPlatform {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "web" => Ok(Self::Web),
            "webview" => Ok(Self::Webview),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PostEmbedSessionsRequestPlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Web => write!(f, "web"),
            Self::Webview => write!(f, "webview"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
