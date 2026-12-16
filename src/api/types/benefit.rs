pub use crate::prelude::*;

/// An add-on attached to a provider quote. `amount` tells the two kinds apart: `0` means the benefit is already included in the cover at no extra cost and must not be sent when issuing; a value greater than `0` means it is optional and is only added if you send its `quote_benefit_id` in the `benefits` array of the Issue Policy API.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Benefit {
    /// Identifies this benefit on this quote. Send the IDs of the paid benefits the customer selected as the `benefits` array when issuing. The same benefit on another provider's quote has a different ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_benefit_id: Option<String>,
    /// The provider's benefit code. Stable across quote requests, so it is the right key for mapping benefits to your own copy and icons, or for remembering a customer's preferences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// English name of the benefit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Arabic name of the benefit. Use this field instead of `name` when rendering Arabic UIs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    /// Price of the benefit in SAR, excluding VAT. `0` means the benefit is included with the cover at no extra cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// VAT on `amount`, in SAR. `0` for included benefits.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vat: Option<f64>,
    /// Provider link to the benefit's terms, when one is supplied. Usually `null`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl Benefit {
    pub fn builder() -> BenefitBuilder {
        <BenefitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BenefitBuilder {
    quote_benefit_id: Option<String>,
    id: Option<String>,
    name: Option<String>,
    name_ar: Option<String>,
    amount: Option<f64>,
    vat: Option<f64>,
    url: Option<String>,
}

impl BenefitBuilder {
    pub fn quote_benefit_id(mut self, value: impl Into<String>) -> Self {
        self.quote_benefit_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn name_ar(mut self, value: impl Into<String>) -> Self {
        self.name_ar = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn vat(mut self, value: f64) -> Self {
        self.vat = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`Benefit`].
    pub fn build(self) -> Result<Benefit, BuildError> {
        Ok(Benefit {
            quote_benefit_id: self.quote_benefit_id,
            id: self.id,
            name: self.name,
            name_ar: self.name_ar,
            amount: self.amount,
            vat: self.vat,
            url: self.url,
        })
    }
}
