pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostEmbedSessionsIdPhotosResponse {
    /// The session id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// The quote request the photos were stored on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_request_id: Option<i64>,
    /// The stored photo URLs, keyed by position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<HashMap<String, serde_json::Value>>,
}

impl PostEmbedSessionsIdPhotosResponse {
    pub fn builder() -> PostEmbedSessionsIdPhotosResponseBuilder {
        <PostEmbedSessionsIdPhotosResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostEmbedSessionsIdPhotosResponseBuilder {
    id: Option<i64>,
    quote_request_id: Option<i64>,
    attachments: Option<HashMap<String, serde_json::Value>>,
}

impl PostEmbedSessionsIdPhotosResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn quote_request_id(mut self, value: i64) -> Self {
        self.quote_request_id = Some(value);
        self
    }

    pub fn attachments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.attachments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostEmbedSessionsIdPhotosResponse`].
    pub fn build(self) -> Result<PostEmbedSessionsIdPhotosResponse, BuildError> {
        Ok(PostEmbedSessionsIdPhotosResponse {
            id: self.id,
            quote_request_id: self.quote_request_id,
            attachments: self.attachments,
        })
    }
}
