pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PostEmbedSessionsRequestDriversItem {
    /// Driver's national ID (starts with 1 for Saudi nationals) or Iqama ID (starts with 2 for residents). Must be exactly 10 digits.
    #[serde(default)]
    pub owner_id: String,
    /// Driver's birthdate in YYYY-MM-DD format. The calendar follows this driver's own ID, not the owner's: for a national ID (starts with 1) give the Hijri (Umm al-Qura) date printed on the ID, for example 1410-06-18; for an Iqama ID (starts with 2) give a Gregorian date. A Gregorian year sent for a Saudi ID is rejected as a date in the future.
    #[serde(default)]
    pub birthdate: NaiveDate,
    /// Percentage of driving for this driver. Valid values are 25, 50, 75, or 100. The sum of all drivers' percentages must equal 100.
    #[serde(default)]
    pub driving_percentage: i64,
}

impl PostEmbedSessionsRequestDriversItem {
    pub fn builder() -> PostEmbedSessionsRequestDriversItemBuilder {
        <PostEmbedSessionsRequestDriversItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostEmbedSessionsRequestDriversItemBuilder {
    owner_id: Option<String>,
    birthdate: Option<NaiveDate>,
    driving_percentage: Option<i64>,
}

impl PostEmbedSessionsRequestDriversItemBuilder {
    pub fn owner_id(mut self, value: impl Into<String>) -> Self {
        self.owner_id = Some(value.into());
        self
    }

    pub fn birthdate(mut self, value: NaiveDate) -> Self {
        self.birthdate = Some(value);
        self
    }

    pub fn driving_percentage(mut self, value: i64) -> Self {
        self.driving_percentage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostEmbedSessionsRequestDriversItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`owner_id`](PostEmbedSessionsRequestDriversItemBuilder::owner_id)
    /// - [`birthdate`](PostEmbedSessionsRequestDriversItemBuilder::birthdate)
    /// - [`driving_percentage`](PostEmbedSessionsRequestDriversItemBuilder::driving_percentage)
    pub fn build(self) -> Result<PostEmbedSessionsRequestDriversItem, BuildError> {
        Ok(PostEmbedSessionsRequestDriversItem {
            owner_id: self
                .owner_id
                .ok_or_else(|| BuildError::missing_field("owner_id"))?,
            birthdate: self
                .birthdate
                .ok_or_else(|| BuildError::missing_field("birthdate"))?,
            driving_percentage: self
                .driving_percentage
                .ok_or_else(|| BuildError::missing_field("driving_percentage"))?,
        })
    }
}
