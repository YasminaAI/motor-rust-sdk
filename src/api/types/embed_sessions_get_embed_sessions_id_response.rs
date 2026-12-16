pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetEmbedSessionsIdResponse {
    /// The session id, for reading it back later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The quote request the embed was opened on. Yours to keep; you never send it back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_request_id: Option<i64>,
    /// What the session was opened for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<GetEmbedSessionsIdResponsePlatform>,
    /// Put this in an iframe or a WebView. Belongs to one customer and expires after an hour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed_url: Option<String>,
    /// When the URL stops working.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub expires_at: Option<DateTime<FixedOffset>>,
    /// The site allowed to frame it. Null for a webview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_origin: Option<String>,
    /// Where the app is reopened. Null for the web.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deep_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Whether the URL has stopped working.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired: Option<bool>,
    /// When the customer first opened it, if they have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_opened_at: Option<DateTime<FixedOffset>>,
    /// Where the customer is redirected after paying. Null when not supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
}

impl GetEmbedSessionsIdResponse {
    pub fn builder() -> GetEmbedSessionsIdResponseBuilder {
        <GetEmbedSessionsIdResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetEmbedSessionsIdResponseBuilder {
    id: Option<i64>,
    quote_request_id: Option<i64>,
    platform: Option<GetEmbedSessionsIdResponsePlatform>,
    embed_url: Option<String>,
    expires_at: Option<DateTime<FixedOffset>>,
    parent_origin: Option<String>,
    deep_link: Option<String>,
    locale: Option<String>,
    expired: Option<bool>,
    first_opened_at: Option<DateTime<FixedOffset>>,
    redirect_url: Option<String>,
}

impl GetEmbedSessionsIdResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn quote_request_id(mut self, value: i64) -> Self {
        self.quote_request_id = Some(value);
        self
    }

    pub fn platform(mut self, value: GetEmbedSessionsIdResponsePlatform) -> Self {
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

    pub fn parent_origin(mut self, value: impl Into<String>) -> Self {
        self.parent_origin = Some(value.into());
        self
    }

    pub fn deep_link(mut self, value: impl Into<String>) -> Self {
        self.deep_link = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn expired(mut self, value: bool) -> Self {
        self.expired = Some(value);
        self
    }

    pub fn first_opened_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_opened_at = Some(value);
        self
    }

    pub fn redirect_url(mut self, value: impl Into<String>) -> Self {
        self.redirect_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetEmbedSessionsIdResponse`].
    pub fn build(self) -> Result<GetEmbedSessionsIdResponse, BuildError> {
        Ok(GetEmbedSessionsIdResponse {
            id: self.id,
            quote_request_id: self.quote_request_id,
            platform: self.platform,
            embed_url: self.embed_url,
            expires_at: self.expires_at,
            parent_origin: self.parent_origin,
            deep_link: self.deep_link,
            locale: self.locale,
            expired: self.expired,
            first_opened_at: self.first_opened_at,
            redirect_url: self.redirect_url,
        })
    }
}
