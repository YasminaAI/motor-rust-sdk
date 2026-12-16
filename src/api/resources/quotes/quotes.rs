use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct QuotesClient {
    pub http_client: HttpClient,
}

impl QuotesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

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
    ///     client.quotes.show_quote(1, None).await;
    /// }
    /// ```
    pub async fn show_quote(
        &self,
        id: i64,
        options: Option<RequestOptions>,
    ) -> Result<QuoteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("quote-requests/{}", id),
                None,
                None,
                options,
            )
            .await
    }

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
    ///     client.quotes.delete_quote(1, None).await;
    /// }
    /// ```
    pub async fn delete_quote(
        &self,
        id: i64,
        options: Option<RequestOptions>,
    ) -> Result<DeleteQuoteRequestsIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("quote-requests/{}", id),
                None,
                None,
                options,
            )
            .await
    }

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
    ///         .quotes
    ///         .list_quotes(
    ///             &ListQuotesQueryRequest {
    ///                 owner_id: Some("1234567890".to_string()),
    ///                 date_from: Some(NaiveDate::parse_from_str("2026-06-01", "%Y-%m-%d").unwrap()),
    ///                 date_to: Some(NaiveDate::parse_from_str("2026-06-30", "%Y-%m-%d").unwrap()),
    ///                 per_page: Some(10),
    ///                 include_aggregates: Some(true),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_quotes(
        &self,
        request: &ListQuotesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedQuoteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "quote-requests",
                None,
                QueryBuilder::new()
                    .string("owner_id", request.owner_id.clone())
                    .date("date_from", request.date_from.clone())
                    .date("date_to", request.date_to.clone())
                    .int("per_page", request.per_page.clone())
                    .bool("include_aggregates", request.include_aggregates.clone())
                    .build(),
                options,
            )
            .await
    }

    /// For getting prices with benefits.
    /// The Quote IDs can be used later to issue a policy
    ///
    /// # Arguments
    ///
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
    ///         .quotes
    ///         .request_quotes(
    ///             &PostQuoteRequestsRequest {
    ///                 otp: "1234".to_string(),
    ///                 owner_id: "7001234567".to_string(),
    ///                 authorized_person_id: Some("1012345678".to_string()),
    ///                 email: "fleet@example.com".to_string(),
    ///                 phone: "0500000000".to_string(),
    ///                 car_sequence_number: Some("123456789".to_string()),
    ///                 is_ownership_transfer: Some(false),
    ///                 car_estimated_cost: 45000.0,
    ///                 car_model_year: Some(2024),
    ///                 drivers: Some(vec![PostQuoteRequestsRequestDriversItem {
    ///                     owner_id: "2345678901".to_string(),
    ///                     birthdate: NaiveDate::parse_from_str("1990-03-15", "%Y-%m-%d").unwrap(),
    ///                     driving_percentage: 100,
    ///                     ..Default::default()
    ///                 }]),
    ///                 birthdate: None,
    ///                 custom_number: None,
    ///                 maker_code: None,
    ///                 model_code: None,
    ///                 body_type_code: None,
    ///                 current_car_owner_id: None,
    ///                 start_date: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn request_quotes(
        &self,
        request: &PostQuoteRequestsRequest,
        options: Option<RequestOptions>,
    ) -> Result<QuoteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "quote-requests",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Uploads the five vehicle photos required for comprehensive cover and registers them with the insurance provider against the selected quote. Call it before requesting the payment OTP: the provider downloads and checks every image during this call, so a photo it cannot read is rejected while the customer can still retake it, rather than after they have paid. All five are required together — a partial set is rejected. The provider keeps the first set of photos it accepts for a vehicle, so a later upload for the same vehicle still returns 200 with `already_registered: true` and leaves the registered photos as they are. The quote_price_id must belong to a comprehensive quote. In the embedded flow, photos stored with Store vehicle photos for an embed session are registered by the embed itself; you do not call this endpoint.
    ///
    /// # Arguments
    ///
    /// * `id` - ID of the quote request the photos belong to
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
    ///         .quotes
    ///         .upload_vehicle_photos(
    ///             11,
    ///             &UploadVehiclePhotosRequest {
    ///                 front: b"test file content".to_vec(),
    ///                 back: b"test file content".to_vec(),
    ///                 right: b"test file content".to_vec(),
    ///                 left: b"test file content".to_vec(),
    ///                 chassis: b"test file content".to_vec(),
    ///                 quote_price_id: "quote_price_id".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn upload_vehicle_photos(
        &self,
        id: i64,
        request: &UploadVehiclePhotosRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostQuoteRequestsIdAttachmentsResponse, ApiError> {
        self.http_client
            .execute_multipart_request(
                Method::POST,
                &format!("quote-requests/{}/attachments", id),
                request.clone().to_multipart(),
                None,
                options,
            )
            .await
    }
}
