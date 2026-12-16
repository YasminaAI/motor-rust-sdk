pub use crate::prelude::*;

/// The quote request as stored by Yasmina. It echoes the values you sent — so a stored response is enough to re-render the customer's page later — and adds the top-level `id` and the `quotes` array of provider offers. Policy issuance points back at one exact selection inside this response: the top-level `id`, one `quotes[].quote_reference_id`, one `quotes[].prices[].quote_price_id` from that same quote, and the `quote_benefit_id` of each paid benefit the customer chose.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QuoteResponse {
    /// Yasmina's identifier for this quote request. Send it as `quote_request_id` when issuing a policy, and use it with the Show Quote and Delete Quote APIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// One entry per offer returned by the insurance providers. Empty when no provider priced this vehicle and driver combination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quotes: Option<Vec<CompanyQuote>>,
    /// Your client identifier. The same value on every quote request you create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// The five vehicle photos once uploaded, keyed by position. `null` until the Upload Vehicle Photos API is called.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<QuoteResponseAttachments>,
    /// When the quote request was made. Read it together with `quotes[].quote_expiry_date` when deciding whether to re-quote.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// When the record last changed, for example after vehicle photos were uploaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
    /// The owner's national ID (starts with 1) or Iqama ID (starts with 2), echoed from the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<String>,
    /// The owner's phone number
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// The owner's birthdate. Hijri for Saudi nationals, Gregorian for others. Null for a company buyer, whose drivers carry their own
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birthdate: Option<NaiveDate>,
    /// The car sequence number, 5 to 10 digits
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_sequence_number: Option<i64>,
    /// Customs card number for an imported vehicle. Present when custom_number was used in the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_number: Option<String>,
    /// Vehicle maker code used to register a customs-card vehicle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker_code: Option<i64>,
    /// Vehicle model code used to register a customs-card vehicle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_code: Option<i64>,
    /// Vehicle body-type code used to register a customs-card vehicle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_type_code: Option<i64>,
    /// Whether it was a car transfer or not
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ownership_transfer: Option<bool>,
    /// The estimated cost of the car
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub car_estimated_cost: Option<f64>,
    /// The car model year
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_model_year: Option<i64>,
    /// Requested policy start date in YYYY-MM-DD. Returned if provided in the quote request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    /// List of drivers associated with this quote request. Returned if drivers were provided in the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drivers: Option<Vec<QuoteResponseDriversItem>>,
    /// The owner's email, echoed from the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The current owner's ID on an ownership transfer. Filled with `owner_id` when `is_ownership_transfer` is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_car_owner_id: Option<String>,
}

impl QuoteResponse {
    pub fn builder() -> QuoteResponseBuilder {
        <QuoteResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuoteResponseBuilder {
    id: Option<i64>,
    quotes: Option<Vec<CompanyQuote>>,
    client_id: Option<String>,
    attachments: Option<QuoteResponseAttachments>,
    created_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    owner_id: Option<String>,
    phone: Option<String>,
    birthdate: Option<NaiveDate>,
    car_sequence_number: Option<i64>,
    custom_number: Option<String>,
    maker_code: Option<i64>,
    model_code: Option<i64>,
    body_type_code: Option<i64>,
    is_ownership_transfer: Option<bool>,
    car_estimated_cost: Option<f64>,
    car_model_year: Option<i64>,
    start_date: Option<NaiveDate>,
    drivers: Option<Vec<QuoteResponseDriversItem>>,
    email: Option<String>,
    current_car_owner_id: Option<String>,
}

impl QuoteResponseBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn quotes(mut self, value: Vec<CompanyQuote>) -> Self {
        self.quotes = Some(value);
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn attachments(mut self, value: QuoteResponseAttachments) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn owner_id(mut self, value: impl Into<String>) -> Self {
        self.owner_id = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn birthdate(mut self, value: NaiveDate) -> Self {
        self.birthdate = Some(value);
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

    pub fn maker_code(mut self, value: i64) -> Self {
        self.maker_code = Some(value);
        self
    }

    pub fn model_code(mut self, value: i64) -> Self {
        self.model_code = Some(value);
        self
    }

    pub fn body_type_code(mut self, value: i64) -> Self {
        self.body_type_code = Some(value);
        self
    }

    pub fn is_ownership_transfer(mut self, value: bool) -> Self {
        self.is_ownership_transfer = Some(value);
        self
    }

    pub fn car_estimated_cost(mut self, value: f64) -> Self {
        self.car_estimated_cost = Some(value);
        self
    }

    pub fn car_model_year(mut self, value: i64) -> Self {
        self.car_model_year = Some(value);
        self
    }

    pub fn start_date(mut self, value: NaiveDate) -> Self {
        self.start_date = Some(value);
        self
    }

    pub fn drivers(mut self, value: Vec<QuoteResponseDriversItem>) -> Self {
        self.drivers = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn current_car_owner_id(mut self, value: impl Into<String>) -> Self {
        self.current_car_owner_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QuoteResponse`].
    pub fn build(self) -> Result<QuoteResponse, BuildError> {
        Ok(QuoteResponse {
            id: self.id,
            quotes: self.quotes,
            client_id: self.client_id,
            attachments: self.attachments,
            created_at: self.created_at,
            updated_at: self.updated_at,
            owner_id: self.owner_id,
            phone: self.phone,
            birthdate: self.birthdate,
            car_sequence_number: self.car_sequence_number,
            custom_number: self.custom_number,
            maker_code: self.maker_code,
            model_code: self.model_code,
            body_type_code: self.body_type_code,
            is_ownership_transfer: self.is_ownership_transfer,
            car_estimated_cost: self.car_estimated_cost,
            car_model_year: self.car_model_year,
            start_date: self.start_date,
            drivers: self.drivers,
            email: self.email,
            current_car_owner_id: self.current_car_owner_id,
        })
    }
}
