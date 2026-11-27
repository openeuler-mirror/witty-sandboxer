//! Sandbox-related data models (`models/sandboxes.py`).
//!
//! Field names follow the Python models; `#[serde(rename_all = "camelCase")]`
//! covers the wire aliases declared with pydantic `alias=`.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::exceptions::InvalidArgumentException;

// --------------------------------------------------------------------------
// Image / platform
// --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxImageAuth {
    pub username: String,
    pub password: String,
}

impl SandboxImageAuth {
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.username.trim().is_empty() {
            return Err(InvalidArgumentException::new("Username cannot be blank"));
        }
        if self.password.trim().is_empty() {
            return Err(InvalidArgumentException::new("Password cannot be blank"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxImageSpec {
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<SandboxImageAuth>,
}

impl SandboxImageSpec {
    pub fn new(image: impl Into<String>) -> Self {
        Self {
            image: image.into(),
            auth: None,
        }
    }

    pub fn with_auth(image: impl Into<String>, auth: SandboxImageAuth) -> Self {
        Self {
            image: image.into(),
            auth: Some(auth),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.image.trim().is_empty() {
            return Err(InvalidArgumentException::new("Image cannot be blank"));
