pub use crate::prelude::*;

/// One offer from one insurance provider. The same company can appear several times in `quotes`: each entry is a distinct combination of cover type (`type`) and repair type (`fix_type`), with its own reference, prices and benefits. Group by `company_name` if you want one card per company.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CompanyQuote {
    /// The provider's identifier for this offer. Send it as `quote_reference_id` to the Issue Policy OTP API and the Issue Policy API. It is unique per offer, not per company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_reference_id: Option<String>,
    /// English name of the insurance company.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Arabic name of the insurance company. Use this field instead of `company_name` when rendering Arabic UIs. Falls back to the English name for companies that are not yet mapped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name_ar: Option<String>,
    /// Absolute CDN URL of the company's wide logo, for quote cards. Empty string when no logo is on file. The CDN host differs between sandbox and production — render the URL as returned rather than rebuilding it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_logo_url: Option<String>,
    /// Absolute CDN URL of the company's square logo, for avatars and list rows. Empty string when none is on file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub square_company_logo_url: Option<String>,
    /// Deprecated. A path relative to Yasmina's own web app rather than a usable URL. Kept for backward compatibility — use `company_logo_url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_logo: Option<String>,
    /// Normalised cover category, and the field to filter and group on. `Comprehensive` covers the customer's own vehicle as well as third parties, `TPL` is third-party liability only, and `TPL +` covers every enhanced third-party product regardless of what the provider calls it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<CompanyQuoteType>,
    /// The provider's own wording for the product, unnormalised (e.g. "TPL Plus", "TPL + OD", "Wafi Smart"). Show this to the customer; filter on `type`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_type_display: Option<String>,
    /// Arabic translation of `insurance_type_display`. Use this field for Arabic UIs. Falls back to the English value for provider-specific products that do not have a translation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub insurance_type_display_ar: Option<String>,
    /// Where a claim is repaired: `Agency` (the manufacturer's authorised dealer, more expensive) or `workshop` (an approved independent garage). Empty on TPL quotes, which carry no own-damage repair. This is the usual reason two quotes from the same company differ in price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_type: Option<String>,
    /// The vehicle value this quote was priced against, in SAR — the provider's own valuation, falling back to the `car_estimated_cost` you sent when the provider does not return one. On Comprehensive quotes it is the ceiling of an own-damage payout.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vehicle_estimated_value: Option<f64>,
    /// When the provider's offer lapses. Validity varies by provider and product, from days to months. After this moment the offer can no longer be issued — request fresh quotes instead of replaying a stored response.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub quote_expiry_date: Option<DateTime<FixedOffset>>,
    /// The price options for this quote, one per deductible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prices: Option<Vec<QuotePrice>>,
    /// The benefits attached to this quote, both the ones included in the cover (`amount` = 0) and the optional paid extras (`amount` > 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub benefits: Option<Vec<Benefit>>,
}

impl CompanyQuote {
    pub fn builder() -> CompanyQuoteBuilder {
        <CompanyQuoteBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompanyQuoteBuilder {
    quote_reference_id: Option<String>,
    company_name: Option<String>,
    company_name_ar: Option<String>,
    company_logo_url: Option<String>,
    square_company_logo_url: Option<String>,
    company_logo: Option<String>,
    r#type: Option<CompanyQuoteType>,
    insurance_type_display: Option<String>,
    insurance_type_display_ar: Option<String>,
    fix_type: Option<String>,
    vehicle_estimated_value: Option<f64>,
    quote_expiry_date: Option<DateTime<FixedOffset>>,
    prices: Option<Vec<QuotePrice>>,
    benefits: Option<Vec<Benefit>>,
}

impl CompanyQuoteBuilder {
    pub fn quote_reference_id(mut self, value: impl Into<String>) -> Self {
        self.quote_reference_id = Some(value.into());
        self
    }

    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    pub fn company_name_ar(mut self, value: impl Into<String>) -> Self {
        self.company_name_ar = Some(value.into());
        self
    }

    pub fn company_logo_url(mut self, value: impl Into<String>) -> Self {
        self.company_logo_url = Some(value.into());
        self
    }

    pub fn square_company_logo_url(mut self, value: impl Into<String>) -> Self {
        self.square_company_logo_url = Some(value.into());
        self
    }

    pub fn company_logo(mut self, value: impl Into<String>) -> Self {
        self.company_logo = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: CompanyQuoteType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn insurance_type_display(mut self, value: impl Into<String>) -> Self {
        self.insurance_type_display = Some(value.into());
        self
    }

    pub fn insurance_type_display_ar(mut self, value: impl Into<String>) -> Self {
        self.insurance_type_display_ar = Some(value.into());
        self
    }

    pub fn fix_type(mut self, value: impl Into<String>) -> Self {
        self.fix_type = Some(value.into());
        self
    }

    pub fn vehicle_estimated_value(mut self, value: f64) -> Self {
        self.vehicle_estimated_value = Some(value);
        self
    }

    pub fn quote_expiry_date(mut self, value: DateTime<FixedOffset>) -> Self {
        self.quote_expiry_date = Some(value);
        self
    }

    pub fn prices(mut self, value: Vec<QuotePrice>) -> Self {
        self.prices = Some(value);
        self
    }

    pub fn benefits(mut self, value: Vec<Benefit>) -> Self {
        self.benefits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CompanyQuote`].
    pub fn build(self) -> Result<CompanyQuote, BuildError> {
        Ok(CompanyQuote {
            quote_reference_id: self.quote_reference_id,
            company_name: self.company_name,
            company_name_ar: self.company_name_ar,
            company_logo_url: self.company_logo_url,
            square_company_logo_url: self.square_company_logo_url,
            company_logo: self.company_logo,
            r#type: self.r#type,
            insurance_type_display: self.insurance_type_display,
            insurance_type_display_ar: self.insurance_type_display_ar,
            fix_type: self.fix_type,
            vehicle_estimated_value: self.vehicle_estimated_value,
            quote_expiry_date: self.quote_expiry_date,
            prices: self.prices,
            benefits: self.benefits,
        })
    }
}
