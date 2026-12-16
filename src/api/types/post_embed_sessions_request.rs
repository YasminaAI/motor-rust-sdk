pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PostEmbedSessionsRequest {
    /// The OTP received by the customer from the Request OTP API
    #[serde(default)]
    pub otp: String,
    /// The buyer's ID, 10 digits. For a person: a national ID (starts with 1 for Saudi nationals) or an Iqama ID (starts with 2 for residents). For a company (SME Motor): its Commercial Registration number (starts with 7), together with authorized_person_id and drivers.
    #[serde(default)]
    pub owner_id: String,
    /// Company buyer only (owner_id starts with 7), and required then: the national ID or Iqama ID of the person authorized to act for the company, who verifies by OTP and signs. Not accepted for an individual buyer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_person_id: Option<String>,
    /// Email address must be valid and belongs to the customer
    #[serde(default)]
    pub email: String,
    /// Phone number must start with 05 and be 10 digits
    #[serde(default)]
    pub phone: String,
    /// Individual buyer only, and required then: the owner's birthdate in YYYY-MM-DD format. For a Saudi national ID (starts with 1) give the Hijri (Umm al-Qura) date printed on the ID, for example 1409-09-14; for an Iqama ID (starts with 2) give a Gregorian date. The owner must be between 18 and 110 years old. A company buyer (owner_id starts with 7) has no birthdate: each of its drivers carries their own, and one sent for a company is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birthdate: Option<NaiveDate>,
    /// Car sequence number must be 5 to 10 digits
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_sequence_number: Option<String>,
    /// Customs card number between 100000 and 9999999999 for an imported vehicle. When provided, maker_code, model_code, and body_type_code are required, and car_sequence_number must be omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_number: Option<String>,
    /// Required with custom_number. Use a code returned by GET /vehicle-makers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maker_code: Option<i64>,
    /// Required with custom_number. Use a code returned by GET /vehicle-models for the selected maker_code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_code: Option<i64>,
    /// Required with custom_number. Use a code returned by GET /vehicle-body-types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_type_code: Option<i64>,
    /// Indicates if the ownership is being transferred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ownership_transfer: Option<bool>,
    /// Required if is_ownership_transfer is true; the current owner's national ID (starts with 1) or Iqama ID (starts with 2). Must be exactly 10 digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_car_owner_id: Option<String>,
    /// Estimated cost of the car
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub car_estimated_cost: f64,
    /// Car model year between 1950 and next year
    #[serde(skip_serializing_if = "Option::is_none")]
    pub car_model_year: Option<i64>,
    /// Desired policy start date in YYYY-MM-DD. Must be between tomorrow and 28 days from today (inclusive). The platform validates this range server-side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    /// List of drivers for the vehicle, up to four. Optional for an individual buyer: when provided, the owner must be among the drivers with at least 25%; when omitted, the owner is the sole driver at 100%. Required for a company buyer (owner_id starts with 7), with at least one driver: a company cannot drive, and its authorized person is not assumed to drive, so list exactly who does. In both cases the driving_percentage values must add up to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drivers: Option<Vec<PostEmbedSessionsRequestDriversItem>>,
    /// Where the session will run. `web` for an iframe, `webview` for a mobile app. There is no default: each one requires a different field below.
    pub platform: PostEmbedSessionsRequestPlatform,
    /// Web only, and required there. The site the iframe will sit on: scheme and domain with nothing after it. Must be one of the iframe hosts registered in API Management. Prohibited for a webview, which has no origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_origin: Option<String>,
    /// WebView only, and required there. Where your app is reopened once the policy is issued, with `?yasmina_policy_id=` added. Must be one of the deep links registered in API Management. Prohibited for the web, which is handed the policy by postMessage instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deep_link: Option<String>,
    /// Optional. Where the customer gets redirected once a successful purchase is made. Include policyID in a query string and it is replaced with the policy's id. Must be on one of your iframe hosts, or one of your deep links for a WebView. Left out, the customer is redirected to the Yasmina confirmation page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// The language the embed opens in. Defaults to the customer's browser.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<PostEmbedSessionsRequestLocale>,
}

impl PostEmbedSessionsRequest {
    pub fn builder() -> PostEmbedSessionsRequestBuilder {
        <PostEmbedSessionsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PostEmbedSessionsRequestBuilder {
    otp: Option<String>,
    owner_id: Option<String>,
    authorized_person_id: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    birthdate: Option<NaiveDate>,
    car_sequence_number: Option<String>,
    custom_number: Option<String>,
    maker_code: Option<i64>,
    model_code: Option<i64>,
    body_type_code: Option<i64>,
    is_ownership_transfer: Option<bool>,
    current_car_owner_id: Option<String>,
    car_estimated_cost: Option<f64>,
    car_model_year: Option<i64>,
    start_date: Option<NaiveDate>,
    drivers: Option<Vec<PostEmbedSessionsRequestDriversItem>>,
    platform: Option<PostEmbedSessionsRequestPlatform>,
    parent_origin: Option<String>,
    deep_link: Option<String>,
    redirect_url: Option<String>,
    locale: Option<PostEmbedSessionsRequestLocale>,
}

impl PostEmbedSessionsRequestBuilder {
    pub fn otp(mut self, value: impl Into<String>) -> Self {
        self.otp = Some(value.into());
        self
    }

    pub fn owner_id(mut self, value: impl Into<String>) -> Self {
        self.owner_id = Some(value.into());
        self
    }

    pub fn authorized_person_id(mut self, value: impl Into<String>) -> Self {
        self.authorized_person_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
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

    pub fn car_sequence_number(mut self, value: impl Into<String>) -> Self {
        self.car_sequence_number = Some(value.into());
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

    pub fn current_car_owner_id(mut self, value: impl Into<String>) -> Self {
        self.current_car_owner_id = Some(value.into());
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

    pub fn drivers(mut self, value: Vec<PostEmbedSessionsRequestDriversItem>) -> Self {
        self.drivers = Some(value);
        self
    }

    pub fn platform(mut self, value: PostEmbedSessionsRequestPlatform) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn parent_origin(mut self, value: impl Into<String>) -> Self {
        self.parent_origin = Some(value.into());
        self
    }

    pub fn deep_link(mut self, value: impl Into<String>) -> Self {
        self.deep_link = Some(value.into());
        self
    }

    pub fn redirect_url(mut self, value: impl Into<String>) -> Self {
        self.redirect_url = Some(value.into());
        self
    }

    pub fn locale(mut self, value: PostEmbedSessionsRequestLocale) -> Self {
        self.locale = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PostEmbedSessionsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`otp`](PostEmbedSessionsRequestBuilder::otp)
    /// - [`owner_id`](PostEmbedSessionsRequestBuilder::owner_id)
    /// - [`email`](PostEmbedSessionsRequestBuilder::email)
    /// - [`phone`](PostEmbedSessionsRequestBuilder::phone)
    /// - [`car_estimated_cost`](PostEmbedSessionsRequestBuilder::car_estimated_cost)
    /// - [`platform`](PostEmbedSessionsRequestBuilder::platform)
    pub fn build(self) -> Result<PostEmbedSessionsRequest, BuildError> {
        Ok(PostEmbedSessionsRequest {
            otp: self.otp.ok_or_else(|| BuildError::missing_field("otp"))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| BuildError::missing_field("owner_id"))?,
            authorized_person_id: self.authorized_person_id,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            phone: self
                .phone
                .ok_or_else(|| BuildError::missing_field("phone"))?,
            birthdate: self.birthdate,
            car_sequence_number: self.car_sequence_number,
            custom_number: self.custom_number,
            maker_code: self.maker_code,
            model_code: self.model_code,
            body_type_code: self.body_type_code,
            is_ownership_transfer: self.is_ownership_transfer,
            current_car_owner_id: self.current_car_owner_id,
            car_estimated_cost: self
                .car_estimated_cost
                .ok_or_else(|| BuildError::missing_field("car_estimated_cost"))?,
            car_model_year: self.car_model_year,
            start_date: self.start_date,
            drivers: self.drivers,
            platform: self
                .platform
                .ok_or_else(|| BuildError::missing_field("platform"))?,
            parent_origin: self.parent_origin,
            deep_link: self.deep_link,
            redirect_url: self.redirect_url,
            locale: self.locale,
        })
    }
}
