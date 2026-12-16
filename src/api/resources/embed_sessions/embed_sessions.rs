use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct EmbedSessionsClient {
    pub http_client: HttpClient,
}

impl EmbedSessionsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Requests quotes and opens an embeddable session on them in one call, and returns a URL to put in an iframe or a WebView. Takes everything Request Quotes takes, plus where the session will run.
    ///
    /// The customer compares quotes, chooses add-ons, gives a payout account, uploads vehicle photos and verifies by OTP inside the embed. The issued policy and its payment link are handed back to your page or your app.
    ///
    /// To show the quotes again after the hour is up, call this again with the same payload. The quote OTP stays valid for hours, so the customer is not asked to verify twice.
    ///
    /// Register the sites and app links a session may be opened for in API Management first.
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
    ///         .embed_sessions
    ///         .create_embed_session(
    ///             &PostEmbedSessionsRequest {
    ///                 otp: "1234".to_string(),
    ///                 owner_id: "7001234567".to_string(),
    ///                 authorized_person_id: Some("1012345678".to_string()),
    ///                 email: "fleet@example.com".to_string(),
    ///                 phone: "0500000000".to_string(),
    ///                 car_sequence_number: Some("123456789".to_string()),
    ///                 is_ownership_transfer: Some(false),
    ///                 car_estimated_cost: 45000.0,
    ///                 car_model_year: Some(2024),
    ///                 drivers: Some(vec![PostEmbedSessionsRequestDriversItem {
    ///                     owner_id: "2345678901".to_string(),
    ///                     birthdate: NaiveDate::parse_from_str("1990-03-15", "%Y-%m-%d").unwrap(),
    ///                     driving_percentage: 100,
    ///                     ..Default::default()
    ///                 }]),
    ///                 platform: PostEmbedSessionsRequestPlatform::Web,
    ///                 parent_origin: Some("https://www.example.com".to_string()),
    ///                 birthdate: None,
    ///                 custom_number: None,
    ///                 maker_code: None,
    ///                 model_code: None,
    ///                 body_type_code: None,
    ///                 current_car_owner_id: None,
    ///                 start_date: None,
    ///                 deep_link: None,
    ///                 redirect_url: None,
    ///                 locale: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_embed_session(
        &self,
        request: &PostEmbedSessionsRequest,
        options: Option<RequestOptions>,
    ) -> Result<EmbedSession, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "embed-sessions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a session you created earlier, including its URL and whether it has expired.
    ///
    /// # Arguments
    ///
    /// * `id` - The session id returned when it was created.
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
    ///     client.embed_sessions.show_embed_session(1, None).await;
    /// }
    /// ```
    pub async fn show_embed_session(
        &self,
        id: i64,
        options: Option<RequestOptions>,
    ) -> Result<GetEmbedSessionsIdResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("embed-sessions/{}", id),
                None,
                None,
                options,
            )
            .await
    }

    /// **Embedded flow only.** If your site or app already holds the five vehicle photos comprehensive cover needs, hand them over here after opening the session and before the customer opens the embed. The customer is then not asked to upload photos inside the frame: Yasmina registers this set with the insurance provider itself, against whichever quotation the customer picks.
    ///
    /// Same files and limits as Upload vehicle photos, without a `quote_price_id`. The photos are checked and stored only; nothing is sent to the provider by this call. All five are required together, and calling it again replaces the stored set.
    ///
    /// Do not use this from a server-to-server integration: there, upload the photos against the selected quote with Upload vehicle photos.
    ///
    /// # Arguments
    ///
    /// * `id` - The session id returned when it was created.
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
    ///         .embed_sessions
    ///         .store_vehicle_photos_for_an_embed_session(
    ///             1,
    ///             &StoreVehiclePhotosForAnEmbedSessionRequest {
    ///                 front: b"test file content".to_vec(),
    ///                 back: b"test file content".to_vec(),
    ///                 right: b"test file content".to_vec(),
    ///                 left: b"test file content".to_vec(),
    ///                 chassis: b"test file content".to_vec(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn store_vehicle_photos_for_an_embed_session(
        &self,
        id: i64,
        request: &StoreVehiclePhotosForAnEmbedSessionRequest,
        options: Option<RequestOptions>,
    ) -> Result<PostEmbedSessionsIdPhotosResponse, ApiError> {
        self.http_client
            .execute_multipart_request(
                Method::POST,
                &format!("embed-sessions/{}/photos", id),
                request.clone().to_multipart(),
                None,
                options,
            )
            .await
    }
}
