pub use crate::prelude::*;

/// Query parameters for listVehicleModels
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListVehicleModelsQueryRequest {
    /// Maker code returned by GET /vehicle-makers.
    #[serde(default)]
    pub maker_code: i64,
    /// Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

impl ListVehicleModelsQueryRequest {
    pub fn builder() -> ListVehicleModelsQueryRequestBuilder {
        <ListVehicleModelsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListVehicleModelsQueryRequestBuilder {
    maker_code: Option<i64>,
    q: Option<String>,
}

impl ListVehicleModelsQueryRequestBuilder {
    pub fn maker_code(mut self, value: i64) -> Self {
        self.maker_code = Some(value);
        self
    }

    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListVehicleModelsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`maker_code`](ListVehicleModelsQueryRequestBuilder::maker_code)
    pub fn build(self) -> Result<ListVehicleModelsQueryRequest, BuildError> {
        Ok(ListVehicleModelsQueryRequest {
            maker_code: self
                .maker_code
                .ok_or_else(|| BuildError::missing_field("maker_code"))?,
            q: self.q,
        })
    }
}
