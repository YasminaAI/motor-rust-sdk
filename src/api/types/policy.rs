pub use crate::prelude::*;

/// A motor policy. The same object is returned by Issue policy and Show policy, and is what the webhooks carry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Policy {
    /// The Yasmina policy id. Quote it in support requests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// 0 awaiting payment, 1 issued, 2 cancelled. It becomes 1 once payment has cleared and the insurer has issued the policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// What the customer paid, in SAR, including VAT.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub price: Option<f64>,
    /// Always 6 for comprehensive motor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<i64>,
    /// The insurer's own policy number, set when the policy is issued. Treat it as free text: insurers use their own formats, and many are not numeric.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_policy_id: Option<String>,
    /// Storage key of the policy document. Use policy_url to download it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_policy: Option<String>,
    /// Link to the policy document. Download the file rather than storing the link, and do not hardcode the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_url: Option<String>,
    /// Link to the invoice, on the same terms as policy_url.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_url: Option<String>,
    /// Where the customer pays. Already used by the time the policy is issued.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_link: Option<String>,
    /// Where the customer is sent after paying, if you supplied one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// First day of cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    /// Last day of cover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<NaiveDate>,
    /// When the policy was created, before payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// When payment cleared. Null until the customer has paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchased_at: Option<DateTime<FixedOffset>>,
    /// When the policy document was attached. For issued policies this is the closest available issue timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploaded_at: Option<DateTime<FixedOffset>>,
    /// The details the policy was issued on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta_data: Option<PolicyMetaData>,
}

impl Policy {
    pub fn builder() -> PolicyBuilder {
        <PolicyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolicyBuilder {
    id: Option<i64>,
    status: Option<i64>,
    price: Option<f64>,
    product_id: Option<i64>,
    provider_policy_id: Option<String>,
    provider_policy: Option<String>,
    policy_url: Option<String>,
    invoice_url: Option<String>,
    payment_link: Option<String>,
    redirect_url: Option<String>,
    start_date: Option<NaiveDate>,
    expiration_date: Option<NaiveDate>,
    created_at: Option<DateTime<FixedOffset>>,
    purchased_at: Option<DateTime<FixedOffset>>,
    uploaded_at: Option<DateTime<FixedOffset>>,
    meta_data: Option<PolicyMetaData>,
}

impl PolicyBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn status(mut self, value: i64) -> Self {
        self.status = Some(value);
        self
    }

    pub fn price(mut self, value: f64) -> Self {
        self.price = Some(value);
        self
    }

    pub fn product_id(mut self, value: i64) -> Self {
        self.product_id = Some(value);
        self
    }

    pub fn provider_policy_id(mut self, value: impl Into<String>) -> Self {
        self.provider_policy_id = Some(value.into());
        self
    }

    pub fn provider_policy(mut self, value: impl Into<String>) -> Self {
        self.provider_policy = Some(value.into());
        self
    }

    pub fn policy_url(mut self, value: impl Into<String>) -> Self {
        self.policy_url = Some(value.into());
        self
    }

    pub fn invoice_url(mut self, value: impl Into<String>) -> Self {
        self.invoice_url = Some(value.into());
        self
    }

    pub fn payment_link(mut self, value: impl Into<String>) -> Self {
        self.payment_link = Some(value.into());
        self
    }

    pub fn redirect_url(mut self, value: impl Into<String>) -> Self {
        self.redirect_url = Some(value.into());
        self
    }

    pub fn start_date(mut self, value: NaiveDate) -> Self {
        self.start_date = Some(value);
        self
    }

    pub fn expiration_date(mut self, value: NaiveDate) -> Self {
        self.expiration_date = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn purchased_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.purchased_at = Some(value);
        self
    }

    pub fn uploaded_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.uploaded_at = Some(value);
        self
    }

    pub fn meta_data(mut self, value: PolicyMetaData) -> Self {
        self.meta_data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Policy`].
    pub fn build(self) -> Result<Policy, BuildError> {
        Ok(Policy {
            id: self.id,
            status: self.status,
            price: self.price,
            product_id: self.product_id,
            provider_policy_id: self.provider_policy_id,
            provider_policy: self.provider_policy,
            policy_url: self.policy_url,
            invoice_url: self.invoice_url,
            payment_link: self.payment_link,
            redirect_url: self.redirect_url,
            start_date: self.start_date,
            expiration_date: self.expiration_date,
            created_at: self.created_at,
            purchased_at: self.purchased_at,
            uploaded_at: self.uploaded_at,
            meta_data: self.meta_data,
        })
    }
}
