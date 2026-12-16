pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VehicleLookupItem {
    /// Provider-compatible vehicle lookup code.
    #[serde(default)]
    pub code: i64,
    /// English display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_en: Option<String>,
    /// Arabic display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
}

impl VehicleLookupItem {
    pub fn builder() -> VehicleLookupItemBuilder {
        <VehicleLookupItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VehicleLookupItemBuilder {
    code: Option<i64>,
    name_en: Option<String>,
    name_ar: Option<String>,
}

impl VehicleLookupItemBuilder {
    pub fn code(mut self, value: i64) -> Self {
        self.code = Some(value);
        self
    }

    pub fn name_en(mut self, value: impl Into<String>) -> Self {
        self.name_en = Some(value.into());
        self
    }

    pub fn name_ar(mut self, value: impl Into<String>) -> Self {
        self.name_ar = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VehicleLookupItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](VehicleLookupItemBuilder::code)
    pub fn build(self) -> Result<VehicleLookupItem, BuildError> {
        Ok(VehicleLookupItem {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            name_en: self.name_en,
            name_ar: self.name_ar,
        })
    }
}
