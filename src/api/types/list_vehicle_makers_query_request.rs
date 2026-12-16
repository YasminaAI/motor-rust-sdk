pub use crate::prelude::*;

/// Query parameters for listVehicleMakers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListVehicleMakersQueryRequest {
    /// Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

impl ListVehicleMakersQueryRequest {
    pub fn builder() -> ListVehicleMakersQueryRequestBuilder {
        <ListVehicleMakersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVehicleMakersQueryRequestBuilder {
    q: Option<String>,
}

impl ListVehicleMakersQueryRequestBuilder {
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListVehicleMakersQueryRequest`].
    pub fn build(self) -> Result<ListVehicleMakersQueryRequest, BuildError> {
        Ok(ListVehicleMakersQueryRequest { q: self.q })
    }
}
