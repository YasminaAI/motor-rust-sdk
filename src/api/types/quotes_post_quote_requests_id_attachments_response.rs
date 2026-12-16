pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PostQuoteRequestsIdAttachmentsResponse {
    /// The stored photo URLs, keyed by position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<HashMap<String, serde_json::Value>>,
    /// True when the provider already held photos for this vehicle from an earlier upload and kept them. Nothing to act on — the quote is ready for the payment OTP either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub already_registered: Option<bool>,
}

impl PostQuoteRequestsIdAttachmentsResponse {
    pub fn builder() -> PostQuoteRequestsIdAttachmentsResponseBuilder {
        <PostQuoteRequestsIdAttachmentsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostQuoteRequestsIdAttachmentsResponseBuilder {
    attachments: Option<HashMap<String, serde_json::Value>>,
    already_registered: Option<bool>,
}

impl PostQuoteRequestsIdAttachmentsResponseBuilder {
    pub fn attachments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn already_registered(mut self, value: bool) -> Self {
        self.already_registered = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostQuoteRequestsIdAttachmentsResponse`].
    pub fn build(self) -> Result<PostQuoteRequestsIdAttachmentsResponse, BuildError> {
        Ok(PostQuoteRequestsIdAttachmentsResponse {
            attachments: self.attachments,
            already_registered: self.already_registered,
        })
    }
}
