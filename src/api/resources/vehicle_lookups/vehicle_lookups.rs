use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct VehicleLookupsClient {
    pub http_client: HttpClient,
}

impl VehicleLookupsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns vehicle makers that have at least one model. Use the returned code when requesting a quote with a customs number.
    ///
    /// # Arguments
    ///
    /// * `q` - Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use yasminaai_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .vehicle_lookups
    ///         .list_vehicle_makers(
    ///             &ListVehicleMakersQueryRequest {
    ///                 q: Some("Toyota".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_vehicle_makers(
        &self,
        request: &ListVehicleMakersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<VehicleLookupItem>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "vehicle-makers",
                None,
                QueryBuilder::new().string("q", request.q.clone()).build(),
                options,
            )
            .await
    }

    /// Returns models belonging to the selected maker. The model code submitted in a customs-number quote must belong to its maker code.
    ///
    /// # Arguments
    ///
    /// * `maker_code` - Maker code returned by GET /vehicle-makers.
    /// * `q` - Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use yasminaai_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .vehicle_lookups
    ///         .list_vehicle_models(
    ///             &ListVehicleModelsQueryRequest {
    ///                 maker_code: 101,
    ///                 q: Some("Toyota".to_string()),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_vehicle_models(
        &self,
        request: &ListVehicleModelsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<VehicleLookupItem>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "vehicle-models",
                None,
                QueryBuilder::new()
                    .int("maker_code", request.maker_code.clone())
                    .string("q", request.q.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Returns body types accepted when requesting a quote with a customs number.
    ///
    /// # Arguments
    ///
    /// * `q` - Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use yasminaai_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .vehicle_lookups
    ///         .list_vehicle_body_types(
    ///             &ListVehicleBodyTypesQueryRequest {
    ///                 q: Some("Toyota".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_vehicle_body_types(
        &self,
        request: &ListVehicleBodyTypesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<VehicleLookupItem>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "vehicle-body-types",
                None,
                QueryBuilder::new().string("q", request.q.clone()).build(),
                options,
            )
            .await
    }
}
