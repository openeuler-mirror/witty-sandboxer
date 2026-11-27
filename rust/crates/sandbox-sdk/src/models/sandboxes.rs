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
        }
        Ok(())
    }
}

impl From<&str> for SandboxImageSpec {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformOs {
    Linux,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformArch {
    Amd64,
    Arm64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformSpec {
    pub os: PlatformOs,
    pub arch: PlatformArch,
}

// --------------------------------------------------------------------------
// Network policy / credential vault
// --------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkRule {
    pub action: RuleAction,
    pub target: String,
}

impl NetworkRule {
    pub fn new(action: RuleAction, target: impl Into<String>) -> Self {
        Self {
            action,
            target: target.into(),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.target.trim().is_empty() {
            return Err(InvalidArgumentException::new(
                "Network rule target cannot be blank",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkPolicy {
    #[serde(rename = "defaultAction", default = "default_deny")]
    pub default_action: RuleAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<NetworkRule>>,
}

fn default_deny() -> RuleAction {
    RuleAction::Deny
}

impl Default for NetworkPolicy {
    fn default() -> Self {
        Self {
            default_action: RuleAction::Deny,
            egress: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialProxyConfig {
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleHook {
    pub command: Vec<String>,
    #[serde(rename = "timeoutSeconds", default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodicLifecycleHook {
    pub name: String,
    pub schedule: String,
    pub command: Vec<String>,
    #[serde(rename = "timeoutSeconds", default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxLifecycle {
    #[serde(rename = "preStart", default, skip_serializing_if = "Option::is_none")]
    pub pre_start: Option<LifecycleHook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub periodic: Option<Vec<PeriodicLifecycleHook>>,
}

impl SandboxLifecycle {
    /// Periodic hook names must be unique.
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if let Some(hooks) = &self.periodic {
            let mut seen = std::collections::HashSet::new();
            for hook in hooks {
                if !seen.insert(hook.name.clone()) {
                    return Err(InvalidArgumentException::new(
                        "Periodic lifecycle hook names must be unique",
                    ));
                }
            }
        }
        Ok(())
    }
