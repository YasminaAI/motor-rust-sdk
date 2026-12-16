pub use crate::prelude::*;

/// One price option inside a provider quote. A quote carries several of these — the same cover at different deductibles — so a higher deductible buys a lower premium. Comprehensive quotes commonly return ten or more options; TPL quotes usually return one.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QuotePrice {
    /// Identifies the price the customer selected. Send it as `quote_price_id` to the Issue Policy OTP API, the Issue Policy API and the Upload Vehicle Photos API. It belongs to one quote only — it must be sent with the `quote_reference_id` of the quote it came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_price_id: Option<String>,
    /// The excess in SAR that the customer pays out of pocket on each claim. `null` on TPL quotes, which have no deductible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deductible: Option<f64>,
    /// Premium for this option in SAR, before VAT.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub subtotal: Option<f64>,
    /// VAT rate applied to the premium, as a percentage.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vat_percentage: Option<f64>,
    /// VAT amount in SAR for this option.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vat: Option<f64>,
    /// `subtotal` + `vat`: what the customer pays for the cover itself. It does not include optional benefits — each paid benefit adds its own `amount` and `vat` on top.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub total: Option<f64>,
}

impl QuotePrice {
    pub fn builder() -> QuotePriceBuilder {
        <QuotePriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QuotePriceBuilder {
    quote_price_id: Option<String>,
    deductible: Option<f64>,
    subtotal: Option<f64>,
    vat_percentage: Option<f64>,
    vat: Option<f64>,
    total: Option<f64>,
}

impl QuotePriceBuilder {
    pub fn quote_price_id(mut self, value: impl Into<String>) -> Self {
        self.quote_price_id = Some(value.into());
        self
    }

    pub fn deductible(mut self, value: f64) -> Self {
        self.deductible = Some(value);
        self
    }

    pub fn subtotal(mut self, value: f64) -> Self {
        self.subtotal = Some(value);
        self
    }

    pub fn vat_percentage(mut self, value: f64) -> Self {
        self.vat_percentage = Some(value);
        self
    }

    pub fn vat(mut self, value: f64) -> Self {
        self.vat = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QuotePrice`].
    pub fn build(self) -> Result<QuotePrice, BuildError> {
        Ok(QuotePrice {
            quote_price_id: self.quote_price_id,
            deductible: self.deductible,
            subtotal: self.subtotal,
            vat_percentage: self.vat_percentage,
            vat: self.vat,
            total: self.total,
        })
    }
}
