# Reference
## VehicleLookups
<details><summary><code>client.vehicle_lookups.<a href="/src/api/resources/vehicle_lookups/client.rs">list_vehicle_makers</a>(q: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;VehicleLookupItem&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns vehicle makers that have at least one model. Use the returned code when requesting a quote with a customs number.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .vehicle_lookups
        .list_vehicle_makers(
            &ListVehicleMakersQueryRequest {
                q: Some("Toyota".to_string()),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**q:** `Option<String>` — Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.vehicle_lookups.<a href="/src/api/resources/vehicle_lookups/client.rs">list_vehicle_models</a>(maker_code: Option&lt;i64&gt;, q: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;VehicleLookupItem&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns models belonging to the selected maker. The model code submitted in a customs-number quote must belong to its maker code.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .vehicle_lookups
        .list_vehicle_models(
            &ListVehicleModelsQueryRequest {
                maker_code: 101,
                q: Some("Toyota".to_string()),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**maker_code:** `i64` — Maker code returned by GET /vehicle-makers.
    
</dd>
</dl>

<dl>
<dd>

**q:** `Option<String>` — Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.vehicle_lookups.<a href="/src/api/resources/vehicle_lookups/client.rs">list_vehicle_body_types</a>(q: Option&lt;Option&lt;String&gt;&gt;) -> Result&lt;Vec&lt;VehicleLookupItem&gt;, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns body types accepted when requesting a quote with a customs number.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .vehicle_lookups
        .list_vehicle_body_types(
            &ListVehicleBodyTypesQueryRequest {
                q: Some("Toyota".to_string()),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**q:** `Option<String>` — Case-insensitive English or Arabic name search. An exact numeric code is also accepted.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Quotes
<details><summary><code>client.quotes.<a href="/src/api/resources/quotes/client.rs">show_quote</a>(id: i64) -> Result&lt;QuoteResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.quotes.show_quote(1, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `i64` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.quotes.<a href="/src/api/resources/quotes/client.rs">delete_quote</a>(id: i64) -> Result&lt;DeleteQuoteRequestsIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.quotes.delete_quote(1, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `i64` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.quotes.<a href="/src/api/resources/quotes/client.rs">list_quotes</a>(owner_id: Option&lt;Option&lt;String&gt;&gt;, date_from: Option&lt;Option&lt;String&gt;&gt;, date_to: Option&lt;Option&lt;String&gt;&gt;, per_page: Option&lt;Option&lt;i64&gt;&gt;, include_aggregates: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;PaginatedQuoteResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .quotes
        .list_quotes(
            &ListQuotesQueryRequest {
                owner_id: Some("1234567890".to_string()),
                date_from: Some(NaiveDate::parse_from_str("2026-06-01", "%Y-%m-%d").unwrap()),
                date_to: Some(NaiveDate::parse_from_str("2026-06-30", "%Y-%m-%d").unwrap()),
                per_page: Some(10),
                include_aggregates: Some(true),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**owner_id:** `Option<String>` — Returns only the quote requests of this owner: the `owner_id` you sent when you requested the quotes.
    
</dd>
</dl>

<dl>
<dd>

**date_from:** `Option<String>` — Inclusive lower bound for quote request creation date.
    
</dd>
</dl>

<dl>
<dd>

**date_to:** `Option<String>` — Inclusive upper bound for quote request creation date.
    
</dd>
</dl>

<dl>
<dd>

**per_page:** `Option<i64>` — Number of quote requests to return per page.
    
</dd>
</dl>

<dl>
<dd>

**include_aggregates:** `Option<bool>` — When true, includes quote request totals and monthly buckets for the filtered result set.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.quotes.<a href="/src/api/resources/quotes/client.rs">request_quotes</a>(request: PostQuoteRequestsRequest) -> Result&lt;QuoteResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

For getting prices with benefits. 
The Quote IDs can be used later to issue a policy
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .quotes
        .request_quotes(
            &PostQuoteRequestsRequest {
                otp: "1234".to_string(),
                owner_id: "7001234567".to_string(),
                authorized_person_id: Some("1012345678".to_string()),
                email: "fleet@example.com".to_string(),
                phone: "0500000000".to_string(),
                car_sequence_number: Some("123456789".to_string()),
                is_ownership_transfer: Some(false),
                car_estimated_cost: 45000.0,
                car_model_year: Some(2024),
                drivers: Some(vec![PostQuoteRequestsRequestDriversItem {
                    owner_id: "2345678901".to_string(),
                    birthdate: NaiveDate::parse_from_str("1990-03-15", "%Y-%m-%d").unwrap(),
                    driving_percentage: 100,
                    ..Default::default()
                }]),
                birthdate: None,
                custom_number: None,
                maker_code: None,
                model_code: None,
                body_type_code: None,
                current_car_owner_id: None,
                start_date: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**otp:** `String` — The OTP received by the customer from the Request OTP API
    
</dd>
</dl>

<dl>
<dd>

**owner_id:** `String` — The buyer's ID, 10 digits. For a person: a national ID (starts with 1 for Saudi nationals) or an Iqama ID (starts with 2 for residents). For a company (SME Motor): its Commercial Registration number (starts with 7), together with authorized_person_id and drivers.
    
</dd>
</dl>

<dl>
<dd>

**authorized_person_id:** `Option<String>` — Company buyer only (owner_id starts with 7), and required then: the national ID or Iqama ID of the person authorized to act for the company, who verifies by OTP and signs. Not accepted for an individual buyer.
    
</dd>
</dl>

<dl>
<dd>

**email:** `String` — Email address must be valid and belongs to the customer
    
</dd>
</dl>

<dl>
<dd>

**phone:** `String` — Phone number must start with 05 and be 10 digits
    
</dd>
</dl>

<dl>
<dd>

**birthdate:** `Option<String>` — Individual buyer only, and required then: the owner's birthdate in YYYY-MM-DD format. For a Saudi national ID (starts with 1) give the Hijri (Umm al-Qura) date printed on the ID, for example 1409-09-14; for an Iqama ID (starts with 2) give a Gregorian date. The owner must be between 18 and 110 years old. A company buyer (owner_id starts with 7) has no birthdate: each of its drivers carries their own, and one sent for a company is ignored.
    
</dd>
</dl>

<dl>
<dd>

**car_sequence_number:** `Option<String>` — Car sequence number must be 5 to 10 digits
    
</dd>
</dl>

<dl>
<dd>

**custom_number:** `Option<String>` — Customs card number between 100000 and 9999999999 for an imported vehicle. When provided, maker_code, model_code, and body_type_code are required, and car_sequence_number must be omitted.
    
</dd>
</dl>

<dl>
<dd>

**maker_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-makers.
    
</dd>
</dl>

<dl>
<dd>

**model_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-models for the selected maker_code.
    
</dd>
</dl>

<dl>
<dd>

**body_type_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-body-types.
    
</dd>
</dl>

<dl>
<dd>

**is_ownership_transfer:** `Option<bool>` — Indicates if the ownership is being transferred
    
</dd>
</dl>

<dl>
<dd>

**current_car_owner_id:** `Option<String>` — Required if is_ownership_transfer is true; the current owner's national ID (starts with 1) or Iqama ID (starts with 2). Must be exactly 10 digits.
    
</dd>
</dl>

<dl>
<dd>

**car_estimated_cost:** `f64` — Estimated cost of the car
    
</dd>
</dl>

<dl>
<dd>

**car_model_year:** `Option<i64>` — Car model year between 1950 and next year
    
</dd>
</dl>

<dl>
<dd>

**start_date:** `Option<String>` — Desired policy start date in YYYY-MM-DD. Must be between tomorrow and 28 days from today (inclusive). The platform validates this range server-side.
    
</dd>
</dl>

<dl>
<dd>

**drivers:** `Option<Vec<PostQuoteRequestsRequestDriversItem>>` — List of drivers for the vehicle, up to four. Optional for an individual buyer: when provided, the owner must be among the drivers with at least 25%; when omitted, the owner is the sole driver at 100%. Required for a company buyer (owner_id starts with 7), with at least one driver: a company cannot drive, and its authorized person is not assumed to drive, so list exactly who does. In both cases the driving_percentage values must add up to 100.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.quotes.<a href="/src/api/resources/quotes/client.rs">upload_vehicle_photos</a>(id: i64) -> Result&lt;PostQuoteRequestsIdAttachmentsResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Uploads the five vehicle photos required for comprehensive cover and registers them with the insurance provider against the selected quote. Call it before requesting the payment OTP: the provider downloads and checks every image during this call, so a photo it cannot read is rejected while the customer can still retake it, rather than after they have paid. All five are required together — a partial set is rejected. The provider keeps the first set of photos it accepts for a vehicle, so a later upload for the same vehicle still returns 200 with `already_registered: true` and leaves the registered photos as they are. The quote_price_id must belong to a comprehensive quote. In the embedded flow, photos stored with Store vehicle photos for an embed session are registered by the embed itself; you do not call this endpoint.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .quotes
        .upload_vehicle_photos(
            11,
            &UploadVehiclePhotosRequest {
                front: b"test file content".to_vec(),
                back: b"test file content".to_vec(),
                right: b"test file content".to_vec(),
                left: b"test file content".to_vec(),
                chassis: b"test file content".to_vec(),
                quote_price_id: "quote_price_id".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `i64` — ID of the quote request the photos belong to
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## EmbedSessions
<details><summary><code>client.embed_sessions.<a href="/src/api/resources/embed_sessions/client.rs">create_embed_session</a>(request: PostEmbedSessionsRequest) -> Result&lt;EmbedSession, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Requests quotes and opens an embeddable session on them in one call, and returns a URL to put in an iframe or a WebView. Takes everything Request Quotes takes, plus where the session will run.

The customer compares quotes, chooses add-ons, gives a payout account, uploads vehicle photos and verifies by OTP inside the embed. The issued policy and its payment link are handed back to your page or your app.

To show the quotes again after the hour is up, call this again with the same payload. The quote OTP stays valid for hours, so the customer is not asked to verify twice.

Register the sites and app links a session may be opened for in API Management first.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .embed_sessions
        .create_embed_session(
            &PostEmbedSessionsRequest {
                otp: "1234".to_string(),
                owner_id: "7001234567".to_string(),
                authorized_person_id: Some("1012345678".to_string()),
                email: "fleet@example.com".to_string(),
                phone: "0500000000".to_string(),
                car_sequence_number: Some("123456789".to_string()),
                is_ownership_transfer: Some(false),
                car_estimated_cost: 45000.0,
                car_model_year: Some(2024),
                drivers: Some(vec![PostEmbedSessionsRequestDriversItem {
                    owner_id: "2345678901".to_string(),
                    birthdate: NaiveDate::parse_from_str("1990-03-15", "%Y-%m-%d").unwrap(),
                    driving_percentage: 100,
                    ..Default::default()
                }]),
                platform: PostEmbedSessionsRequestPlatform::Web,
                parent_origin: Some("https://www.example.com".to_string()),
                birthdate: None,
                custom_number: None,
                maker_code: None,
                model_code: None,
                body_type_code: None,
                current_car_owner_id: None,
                start_date: None,
                deep_link: None,
                redirect_url: None,
                locale: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**otp:** `String` — The OTP received by the customer from the Request OTP API
    
</dd>
</dl>

<dl>
<dd>

**owner_id:** `String` — The buyer's ID, 10 digits. For a person: a national ID (starts with 1 for Saudi nationals) or an Iqama ID (starts with 2 for residents). For a company (SME Motor): its Commercial Registration number (starts with 7), together with authorized_person_id and drivers.
    
</dd>
</dl>

<dl>
<dd>

**authorized_person_id:** `Option<String>` — Company buyer only (owner_id starts with 7), and required then: the national ID or Iqama ID of the person authorized to act for the company, who verifies by OTP and signs. Not accepted for an individual buyer.
    
</dd>
</dl>

<dl>
<dd>

**email:** `String` — Email address must be valid and belongs to the customer
    
</dd>
</dl>

<dl>
<dd>

**phone:** `String` — Phone number must start with 05 and be 10 digits
    
</dd>
</dl>

<dl>
<dd>

**birthdate:** `Option<String>` — Individual buyer only, and required then: the owner's birthdate in YYYY-MM-DD format. For a Saudi national ID (starts with 1) give the Hijri (Umm al-Qura) date printed on the ID, for example 1409-09-14; for an Iqama ID (starts with 2) give a Gregorian date. The owner must be between 18 and 110 years old. A company buyer (owner_id starts with 7) has no birthdate: each of its drivers carries their own, and one sent for a company is ignored.
    
</dd>
</dl>

<dl>
<dd>

**car_sequence_number:** `Option<String>` — Car sequence number must be 5 to 10 digits
    
</dd>
</dl>

<dl>
<dd>

**custom_number:** `Option<String>` — Customs card number between 100000 and 9999999999 for an imported vehicle. When provided, maker_code, model_code, and body_type_code are required, and car_sequence_number must be omitted.
    
</dd>
</dl>

<dl>
<dd>

**maker_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-makers.
    
</dd>
</dl>

<dl>
<dd>

**model_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-models for the selected maker_code.
    
</dd>
</dl>

<dl>
<dd>

**body_type_code:** `Option<i64>` — Required with custom_number. Use a code returned by GET /vehicle-body-types.
    
</dd>
</dl>

<dl>
<dd>

**is_ownership_transfer:** `Option<bool>` — Indicates if the ownership is being transferred
    
</dd>
</dl>

<dl>
<dd>

**current_car_owner_id:** `Option<String>` — Required if is_ownership_transfer is true; the current owner's national ID (starts with 1) or Iqama ID (starts with 2). Must be exactly 10 digits.
    
</dd>
</dl>

<dl>
<dd>

**car_estimated_cost:** `f64` — Estimated cost of the car
    
</dd>
</dl>

<dl>
<dd>

**car_model_year:** `Option<i64>` — Car model year between 1950 and next year
    
</dd>
</dl>

<dl>
<dd>

**start_date:** `Option<String>` — Desired policy start date in YYYY-MM-DD. Must be between tomorrow and 28 days from today (inclusive). The platform validates this range server-side.
    
</dd>
</dl>

<dl>
<dd>

**drivers:** `Option<Vec<PostEmbedSessionsRequestDriversItem>>` — List of drivers for the vehicle, up to four. Optional for an individual buyer: when provided, the owner must be among the drivers with at least 25%; when omitted, the owner is the sole driver at 100%. Required for a company buyer (owner_id starts with 7), with at least one driver: a company cannot drive, and its authorized person is not assumed to drive, so list exactly who does. In both cases the driving_percentage values must add up to 100.
    
</dd>
</dl>

<dl>
<dd>

**platform:** `PostEmbedSessionsRequestPlatform` — Where the session will run. `web` for an iframe, `webview` for a mobile app. There is no default: each one requires a different field below.
    
</dd>
</dl>

<dl>
<dd>

**parent_origin:** `Option<String>` — Web only, and required there. The site the iframe will sit on: scheme and domain with nothing after it. Must be one of the iframe hosts registered in API Management. Prohibited for a webview, which has no origin.
    
</dd>
</dl>

<dl>
<dd>

**deep_link:** `Option<String>` — WebView only, and required there. Where your app is reopened once the policy is issued, with `?yasmina_policy_id=` added. Must be one of the deep links registered in API Management. Prohibited for the web, which is handed the policy by postMessage instead.
    
</dd>
</dl>

<dl>
<dd>

**redirect_url:** `Option<String>` — Optional. Where the customer gets redirected once a successful purchase is made. Include policyID in a query string and it is replaced with the policy's id. Must be on one of your iframe hosts, or one of your deep links for a WebView. Left out, the customer is redirected to the Yasmina confirmation page.
    
</dd>
</dl>

<dl>
<dd>

**locale:** `Option<PostEmbedSessionsRequestLocale>` — The language the embed opens in. Defaults to the customer's browser.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.embed_sessions.<a href="/src/api/resources/embed_sessions/client.rs">show_embed_session</a>(id: i64) -> Result&lt;GetEmbedSessionsIdResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Returns a session you created earlier, including its URL and whether it has expired.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.embed_sessions.show_embed_session(1, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `i64` — The session id returned when it was created.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.embed_sessions.<a href="/src/api/resources/embed_sessions/client.rs">store_vehicle_photos_for_an_embed_session</a>(id: i64) -> Result&lt;PostEmbedSessionsIdPhotosResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

**Embedded flow only.** If your site or app already holds the five vehicle photos comprehensive cover needs, hand them over here after opening the session and before the customer opens the embed. The customer is then not asked to upload photos inside the frame: Yasmina registers this set with the insurance provider itself, against whichever quotation the customer picks.

Same files and limits as Upload vehicle photos, without a `quote_price_id`. The photos are checked and stored only; nothing is sent to the provider by this call. All five are required together, and calling it again replaces the stored set.

Do not use this from a server-to-server integration: there, upload the photos against the selected quote with Upload vehicle photos.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .embed_sessions
        .store_vehicle_photos_for_an_embed_session(
            1,
            &StoreVehiclePhotosForAnEmbedSessionRequest {
                front: b"test file content".to_vec(),
                back: b"test file content".to_vec(),
                right: b"test file content".to_vec(),
                left: b"test file content".to_vec(),
                chassis: b"test file content".to_vec(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**id:** `i64` — The session id returned when it was created.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## Policies
<details><summary><code>client.policies.<a href="/src/api/resources/policies/client.rs">show_policy</a>(car_policy: i64) -> Result&lt;Policy, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Show a specific policy
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client.policies.show_policy(1, None).await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**car_policy:** `i64` 
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.policies.<a href="/src/api/resources/policies/client.rs">list_policies</a>(quote_request_id: Option&lt;Option&lt;i64&gt;&gt;, quote_price_id: Option&lt;Option&lt;String&gt;&gt;, provider_policy_id: Option&lt;Option&lt;i64&gt;&gt;, car_sequence_number: Option&lt;Option&lt;String&gt;&gt;, new_owner_id: Option&lt;Option&lt;String&gt;&gt;, previous_owner_id: Option&lt;Option&lt;String&gt;&gt;, status: Option&lt;Option&lt;i64&gt;&gt;, min_price: Option&lt;Option&lt;f64&gt;&gt;, max_price: Option&lt;Option&lt;f64&gt;&gt;, per_page: Option&lt;Option&lt;i64&gt;&gt;, date_from: Option&lt;Option&lt;String&gt;&gt;, date_to: Option&lt;Option&lt;String&gt;&gt;, include_aggregates: Option&lt;Option&lt;bool&gt;&gt;) -> Result&lt;PaginatedPolicyResponse, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Listing requested policies
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .policies
        .list_policies(
            &ListPoliciesQueryRequest {
                date_from: Some(NaiveDate::parse_from_str("2026-06-01", "%Y-%m-%d").unwrap()),
                date_to: Some(NaiveDate::parse_from_str("2026-06-30", "%Y-%m-%d").unwrap()),
                include_aggregates: Some(true),
                ..Default::default()
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**quote_request_id:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**quote_price_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**provider_policy_id:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**car_sequence_number:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**new_owner_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**previous_owner_id:** `Option<String>` 
    
</dd>
</dl>

<dl>
<dd>

**status:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**min_price:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**max_price:** `Option<f64>` 
    
</dd>
</dl>

<dl>
<dd>

**per_page:** `Option<i64>` 
    
</dd>
</dl>

<dl>
<dd>

**date_from:** `Option<String>` — Inclusive lower bound for the policy date. For issued policies (`status=1`), this filters by `uploaded_at` (the provider policy issue timestamp) and falls back to `created_at` when `uploaded_at` is unavailable. For other statuses, this filters by `created_at`.
    
</dd>
</dl>

<dl>
<dd>

**date_to:** `Option<String>` — Inclusive upper bound for the policy date. For issued policies (`status=1`), this filters by `uploaded_at` (the provider policy issue timestamp) and falls back to `created_at` when `uploaded_at` is unavailable. For other statuses, this filters by `created_at`.
    
</dd>
</dl>

<dl>
<dd>

**include_aggregates:** `Option<bool>` — When true, includes policy totals, total price, and monthly buckets for the filtered result set.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.policies.<a href="/src/api/resources/policies/client.rs">issue_policy</a>(request: PostPoliciesRequest) -> Result&lt;Policy, ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

For issuing a new policy
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .policies
        .issue_policy(
            &PostPoliciesRequest {
                otp: "1234".to_string(),
                quote_request_id: 123,
                quote_reference_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
                quote_price_id: "550e8400-e29b-41d4-a716-446655440001".to_string(),
                benefits: None,
                extra_fields: None,
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**otp:** `String` — The OTP received by the customer from the Issue OTP API
    
</dd>
</dl>

<dl>
<dd>

**quote_request_id:** `i64` — ID of the car quote request
    
</dd>
</dl>

<dl>
<dd>

**quote_reference_id:** `String` — Unique identifier for the quote reference ID (coming from POST /quote-requests)
    
</dd>
</dl>

<dl>
<dd>

**quote_price_id:** `String` — Unique identifier for the quote price ID that exists inside a quote item (coming from POST /quote-requests)
    
</dd>
</dl>

<dl>
<dd>

**benefits:** `Option<Vec<String>>` — List of benefit UUIDs
    
</dd>
</dl>

<dl>
<dd>

**extra_fields:** `Option<std::collections::HashMap<String, serde_json::Value>>` — Optional free-form object with additional fields. Total JSON-encoded size must not exceed 255 characters.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

## OtPs
<details><summary><code>client.ot_ps.<a href="/src/api/resources/ot_ps/client.rs">request_otp_for_quote_verification</a>(request: PostQuoteOtpRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Sends a quote verification OTP to the provided email and phone number. The OTP remains valid for 8 hours and can be reused for multiple quote requests during that period. Requesting a new quote OTP invalidates the previous one.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .ot_ps
        .request_otp_for_quote_verification(
            &PostQuoteOtpRequest {
                email: "someone@example.com".to_string(),
                phone: "0501234567".to_string(),
                owner_id: "1012345678".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**email:** `String` — Email address of the car owner
    
</dd>
</dl>

<dl>
<dd>

**phone:** `String` — Phone number starting with 05 and containing 10 digits
    
</dd>
</dl>

<dl>
<dd>

**owner_id:** `String` — National ID or Iqama ID of the car owner (10 digits). For a company buyer, the authorized person's ID: they receive and enter the code.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

<details><summary><code>client.ot_ps.<a href="/src/api/resources/ot_ps/client.rs">request_otp_for_issuing_policy</a>(request: PostIssueOtpRequest) -> Result&lt;(), ApiError&gt;</code></summary>
<dl>
<dd>

#### 📝 Description

<dl>
<dd>

<dl>
<dd>

Sends a separate policy issuance OTP. This OTP is valid for 15 minutes and must be submitted to POST /policies before it expires. The 8-hour quote OTP validity does not apply to policy issuance.
</dd>
</dl>
</dd>
</dl>

#### 🔌 Usage

<dl>
<dd>

<dl>
<dd>

```rust
use yasminaai_api::prelude::*;

#[tokio::main]
async fn main() {
    let config = ClientConfig {
        token: Some("<token>".to_string()),
        ..Default::default()
    };
    let client = ApiClient::new(config).expect("Failed to build client");
    client
        .ot_ps
        .request_otp_for_issuing_policy(
            &PostIssueOtpRequest {
                email: "someone@example.com".to_string(),
                phone: "0501234567".to_string(),
                owner_id: "1012345678".to_string(),
                quote_request_id: 123,
                quote_reference_id: "550e8400-e29b-41d4-a716-446655440000".to_string(),
                quote_price_id: "550e8400-e29b-41d4-a716-446655440001".to_string(),
                iban: "SA0380000000608010167519".to_string(),
            },
            None,
        )
        .await;
}
```
</dd>
</dl>
</dd>
</dl>

#### ⚙️ Parameters

<dl>
<dd>

<dl>
<dd>

**email:** `String` — Email address of the car owner
    
</dd>
</dl>

<dl>
<dd>

**phone:** `String` — Phone number starting with 05 and containing 10 digits
    
</dd>
</dl>

<dl>
<dd>

**owner_id:** `String` — National ID or Iqama ID of the car owner (10 digits)
    
</dd>
</dl>

<dl>
<dd>

**quote_request_id:** `i64` — ID of the car quote request
    
</dd>
</dl>

<dl>
<dd>

**quote_reference_id:** `String` — Unique identifier for the quote reference ID (coming from POST /quote-requests)
    
</dd>
</dl>

<dl>
<dd>

**quote_price_id:** `String` — Unique identifier for the quote price ID that exists inside a quote item (coming from POST /quote-requests)
    
</dd>
</dl>

<dl>
<dd>

**iban:** `String` — The customer's Saudi IBAN: SA followed by 22 alphanumeric characters, no spaces. It must be a valid Saudi IBAN (correct check digits), so made-up values are rejected. It is sent to the insurance provider with the payment OTP request and used to transfer claim settlements and refunds to the customer; the account is never charged.
    
</dd>
</dl>
</dd>
</dl>


</dd>
</dl>
</details>

