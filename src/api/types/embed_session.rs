pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EmbedSession {
    /// The session id, for reading it back later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The quote request the embed was opened on. Yours to keep; you never send it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_request_id: Option<i64>,
    /// What the session was opened for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<EmbedSessionPlatform>,
    /// Put this in an iframe or a WebView. Belongs to one customer and expires after an hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed_url: Option<String>,
    /// When the URL stops working.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expires_at: Option<DateTime<FixedOffset>>,
}

impl EmbedSession {
    pub fn builder() -> EmbedSessionBuilder {
        <EmbedSessionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmbedSessionBuilder {
    id: Option<i64>,
    quote_request_id: Option<i64>,
    platform: Option<EmbedSessionPlatform>,
    embed_url: Option<String>,
    expires_at: Option<DateTime<FixedOffset>>,
}

impl EmbedSessionBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn quote_request_id(mut self, value: i64) -> Self {
        self.quote_request_id = Some(value);
        self
    }

    pub fn platform(mut self, value: EmbedSessionPlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn embed_url(mut self, value: impl Into<String>) -> Self {
        self.embed_url = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmbedSession`].
    pub fn build(self) -> Result<EmbedSession, BuildError> {
        Ok(EmbedSession {
            id: self.id,
            quote_request_id: self.quote_request_id,
            platform: self.platform,
            embed_url: self.embed_url,
            expires_at: self.expires_at,
        })
    }
}
