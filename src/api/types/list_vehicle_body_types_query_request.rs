pub use crate::prelude::*;

/// Query parameters for listVehicleBodyTypes
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListVehicleBodyTypesQueryRequest {
    /// Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

impl ListVehicleBodyTypesQueryRequest {
    pub fn builder() -> ListVehicleBodyTypesQueryRequestBuilder {
        <ListVehicleBodyTypesQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVehicleBodyTypesQueryRequestBuilder {
    q: Option<String>,
}

impl ListVehicleBodyTypesQueryRequestBuilder {
    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListVehicleBodyTypesQueryRequest`].
    pub fn build(self) -> Result<ListVehicleBodyTypesQueryRequest, BuildError> {
        Ok(ListVehicleBodyTypesQueryRequest { q: self.q })
    }
}
