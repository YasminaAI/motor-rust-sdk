pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UploadVehiclePhotosRequest {
    #[serde(default)]
    pub quote_price_id: String,
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub front: Vec<u8>,
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub back: Vec<u8>,
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub right: Vec<u8>,
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub left: Vec<u8>,
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub chassis: Vec<u8>,
}
impl UploadVehiclePhotosRequest {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
        let mut form = reqwest::multipart::Form::new();

        form = form.part(
            "front",
            reqwest::multipart::Part::bytes(self.front.clone())
                .file_name("front")
                .mime_str("application/octet-stream")
                .unwrap(),
        );

        form = form.part(
            "back",
            reqwest::multipart::Part::bytes(self.back.clone())
                .file_name("back")
                .mime_str("application/octet-stream")
                .unwrap(),
        );

        form = form.part(
            "right",
            reqwest::multipart::Part::bytes(self.right.clone())
                .file_name("right")
                .mime_str("application/octet-stream")
                .unwrap(),
        );

        form = form.part(
            "left",
            reqwest::multipart::Part::bytes(self.left.clone())
                .file_name("left")
                .mime_str("application/octet-stream")
                .unwrap(),
        );

        form = form.part(
            "chassis",
            reqwest::multipart::Part::bytes(self.chassis.clone())
                .file_name("chassis")
                .mime_str("application/octet-stream")
                .unwrap(),
        );

        form = form.text("quote_price_id", self.quote_price_id.clone());

        form
    }
}

impl UploadVehiclePhotosRequest {
    pub fn builder() -> UploadVehiclePhotosRequestBuilder {
        <UploadVehiclePhotosRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UploadVehiclePhotosRequestBuilder {
    quote_price_id: Option<String>,
    front: Option<Vec<u8>>,
    back: Option<Vec<u8>>,
    right: Option<Vec<u8>>,
    left: Option<Vec<u8>>,
    chassis: Option<Vec<u8>>,
}

impl UploadVehiclePhotosRequestBuilder {
    pub fn quote_price_id(mut self, value: impl Into<String>) -> Self {
        self.quote_price_id = Some(value.into());
        self
    }

    pub fn front(mut self, value: Vec<u8>) -> Self {
        self.front = Some(value);
        self
    }

    pub fn back(mut self, value: Vec<u8>) -> Self {
        self.back = Some(value);
        self
    }

    pub fn right(mut self, value: Vec<u8>) -> Self {
        self.right = Some(value);
        self
    }

    pub fn left(mut self, value: Vec<u8>) -> Self {
        self.left = Some(value);
        self
    }

    pub fn chassis(mut self, value: Vec<u8>) -> Self {
        self.chassis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UploadVehiclePhotosRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`quote_price_id`](UploadVehiclePhotosRequestBuilder::quote_price_id)
    /// - [`front`](UploadVehiclePhotosRequestBuilder::front)
    /// - [`back`](UploadVehiclePhotosRequestBuilder::back)
    /// - [`right`](UploadVehiclePhotosRequestBuilder::right)
    /// - [`left`](UploadVehiclePhotosRequestBuilder::left)
    /// - [`chassis`](UploadVehiclePhotosRequestBuilder::chassis)
    pub fn build(self) -> Result<UploadVehiclePhotosRequest, BuildError> {
        Ok(UploadVehiclePhotosRequest {
            quote_price_id: self
                .quote_price_id
                .ok_or_else(|| BuildError::missing_field("quote_price_id"))?,
            front: self
                .front
                .ok_or_else(|| BuildError::missing_field("front"))?,
            back: self.back.ok_or_else(|| BuildError::missing_field("back"))?,
            right: self
                .right
                .ok_or_else(|| BuildError::missing_field("right"))?,
            left: self.left.ok_or_else(|| BuildError::missing_field("left"))?,
            chassis: self
                .chassis
                .ok_or_else(|| BuildError::missing_field("chassis"))?,
        })
    }
}
