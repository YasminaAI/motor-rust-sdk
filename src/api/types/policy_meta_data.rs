pub use crate::prelude::*;

/// The details the policy was issued on.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolicyMetaData {
    /// Comprehensive or TPL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_type: Option<String>,
    /// The insurer behind the policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_company: Option<String>,
    /// The quote request this policy came from. Use it to tie the policy back to your own record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_request_id: Option<i64>,
    /// The quote the customer chose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_reference_id: Option<String>,
    /// The priced option the customer chose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_price_id: Option<String>,
    /// When that price stopped being valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub quote_expiry_date: Option<DateTime<FixedOffset>>,
    /// First day of cover, as sent when the policy was issued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_start_date: Option<NaiveDate>,
    /// National or Iqama id of the person insured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_owner_id: Option<String>,
    /// Set when the vehicle is being transferred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_owner_id: Option<String>,
    /// The vehicle, when identified by sequence number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_sequence_number: Option<i64>,
    /// The vehicle, when identified by customs card number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_number: Option<String>,
    /// The customer's payout account. Refunds are transferred to it; it is never charged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
    /// The optional add-ons the customer chose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub benefits: Option<Vec<String>>,
}

impl PolicyMetaData {
    pub fn builder() -> PolicyMetaDataBuilder {
        <PolicyMetaDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolicyMetaDataBuilder {
    insurance_type: Option<String>,
    insurance_company: Option<String>,
    quote_request_id: Option<i64>,
    quote_reference_id: Option<String>,
    quote_price_id: Option<String>,
    quote_expiry_date: Option<DateTime<FixedOffset>>,
    policy_start_date: Option<NaiveDate>,
    new_owner_id: Option<String>,
    previous_owner_id: Option<String>,
    car_sequence_number: Option<i64>,
    custom_number: Option<String>,
    iban: Option<String>,
    benefits: Option<Vec<String>>,
}

impl PolicyMetaDataBuilder {
    pub fn insurance_type(mut self, value: impl Into<String>) -> Self {
        self.insurance_type = Some(value.into());
        self
    }

    pub fn insurance_company(mut self, value: impl Into<String>) -> Self {
        self.insurance_company = Some(value.into());
        self
    }

    pub fn quote_request_id(mut self, value: i64) -> Self {
        self.quote_request_id = Some(value);
        self
    }

    pub fn quote_reference_id(mut self, value: impl Into<String>) -> Self {
        self.quote_reference_id = Some(value.into());
        self
    }

    pub fn quote_price_id(mut self, value: impl Into<String>) -> Self {
        self.quote_price_id = Some(value.into());
        self
    }

    pub fn quote_expiry_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.quote_expiry_date = Some(value);
        self
    }

    pub fn policy_start_date(mut self, value: NaiveDate) -> Self {
        self.policy_start_date = Some(value);
        self
    }

    pub fn new_owner_id(mut self, value: impl Into<String>) -> Self {
        self.new_owner_id = Some(value.into());
        self
    }

    pub fn previous_owner_id(mut self, value: impl Into<String>) -> Self {
        self.previous_owner_id = Some(value.into());
        self
    }

    pub fn car_sequence_number(mut self, value: i64) -> Self {
        self.car_sequence_number = Some(value);
        self
    }

    pub fn custom_number(mut self, value: impl Into<String>) -> Self {
        self.custom_number = Some(value.into());
        self
    }

    pub fn iban(mut self, value: impl Into<String>) -> Self {
        self.iban = Some(value.into());
        self
    }

    pub fn benefits(mut self, value: Vec<String>) -> Self {
        self.benefits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PolicyMetaData`].
    pub fn build(self) -> Result<PolicyMetaData, BuildError> {
        Ok(PolicyMetaData {
            insurance_type: self.insurance_type,
            insurance_company: self.insurance_company,
            quote_request_id: self.quote_request_id,
            quote_reference_id: self.quote_reference_id,
            quote_price_id: self.quote_price_id,
            quote_expiry_date: self.quote_expiry_date,
            policy_start_date: self.policy_start_date,
            new_owner_id: self.new_owner_id,
            previous_owner_id: self.previous_owner_id,
            car_sequence_number: self.car_sequence_number,
            custom_number: self.custom_number,
            iban: self.iban,
            benefits: self.benefits,
        })
    }
}
