//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **VehicleLookups**
//! - **Quotes**
//! - **EmbedSessions**
//! - **Policies**
//! - **OtPs**

use crate::{ApiError, ClientConfig};

pub mod embed_sessions;
pub mod ot_ps;
pub mod policies;
pub mod quotes;
pub mod vehicle_lookups;
pub struct ApiClient {
    pub config: ClientConfig,
    pub vehicle_lookups: VehicleLookupsClient,
    pub quotes: QuotesClient,
    pub embed_sessions: EmbedSessionsClient,
    pub policies: PoliciesClient,
    pub ot_ps: OtPsClient,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            vehicle_lookups: VehicleLookupsClient::new(config.clone())?,
            quotes: QuotesClient::new(config.clone())?,
            embed_sessions: EmbedSessionsClient::new(config.clone())?,
            policies: PoliciesClient::new(config.clone())?,
            ot_ps: OtPsClient::new(config.clone())?,
        })
    }
}

pub use embed_sessions::EmbedSessionsClient;
pub use ot_ps::OtPsClient;
pub use policies::PoliciesClient;
pub use quotes::QuotesClient;
pub use vehicle_lookups::VehicleLookupsClient;
