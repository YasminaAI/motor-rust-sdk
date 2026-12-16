pub use crate::prelude::*;

/// The five vehicle photos once uploaded, keyed by position. `null` until the Upload Vehicle Photos API is called.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QuoteResponseAttachments {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub front: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chassis: Option<String>,
}

impl QuoteResponseAttachments {
    pub fn builder() -> QuoteResponseAttachmentsBuilder {
        <QuoteResponseAttachmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteResponseAttachmentsBuilder {
    front: Option<String>,
    back: Option<String>,
    right: Option<String>,
    left: Option<String>,
    chassis: Option<String>,
}

impl QuoteResponseAttachmentsBuilder {
    pub fn front(mut self, value: impl Into<String>) -> Self {
        self.front = Some(value.into());
        self
    }

    pub fn back(mut self, value: impl Into<String>) -> Self {
        self.back = Some(value.into());
        self
    }

    pub fn right(mut self, value: impl Into<String>) -> Self {
        self.right = Some(value.into());
        self
    }

    pub fn left(mut self, value: impl Into<String>) -> Self {
        self.left = Some(value.into());
        self
    }

    pub fn chassis(mut self, value: impl Into<String>) -> Self {
        self.chassis = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteResponseAttachments`].
    pub fn build(self) -> Result<QuoteResponseAttachments, BuildError> {
        Ok(QuoteResponseAttachments {
            front: self.front,
            back: self.back,
            right: self.right,
            left: self.left,
            chassis: self.chassis,
        })
    }
}
