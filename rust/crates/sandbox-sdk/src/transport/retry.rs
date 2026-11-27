//! Retry policy, event and cause enums (`transport/retry.py`). No HTTP dependency.

use std::collections::HashSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// RFC 9110 §9.2.2 idempotent methods.
pub const IDEMPOTENT_METHODS: &[&str] = &["GET", "HEAD", "PUT", "DELETE", "OPTIONS"];

pub fn is_idempotent_method(method: &str) -> bool {
    IDEMPOTENT_METHODS
        .iter()
        .any(|m| m.eq_ignore_ascii_case(method))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JitterMode {
    None,
    Full,
    Decorrelated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryCause {
    PreSend,
    OpaqueTransport,
    ReadTimeout,
    WriteTimeout,
    UnexpectedEof,
    Status408,
    Status425,
    Status429,
    Status500,
    Status502,
    Status503,
    Status504,
    StatusOther,
}

impl RetryCause {
    pub fn for_status(status_code: u16) -> Self {
        match status_code {
            408 => Self::Status408,
            425 => Self::Status425,
            429 => Self::Status429,
            500 => Self::Status500,
            502 => Self::Status502,
            503 => Self::Status503,
            504 => Self::Status504,
            _ => Self::StatusOther,
        }
    }
}

/// Payload passed to `on_retry` before each backoff sleep.
#[derive(Debug, Clone)]
pub struct RetryEvent {
    /// 1-based index of the upcoming attempt (retry #1 is `attempt = 2`).
    pub attempt: u32,
    pub retries_used: u32,
    pub method: String,
    pub url: String,
    pub cause: RetryCause,
    pub status_code: Option<u16>,
    pub backoff: Duration,
    pub request_id: Option<String>,
}

pub type RetryHook = std::sync::Arc<dyn Fn(&RetryEvent) + Send + Sync>;

fn default_max_retries() -> u32 {
    3
}
fn default_initial_backoff() -> Duration {
    Duration::from_millis(500)
}
fn default_max_backoff() -> Duration {
    Duration::from_secs(30)
}
fn default_multiplier() -> f64 {
    2.0
}
fn default_idempotent_statuses() -> HashSet<u16> {
    [429u16, 502, 503].into_iter().collect()
}

/// Retry configuration (`RetryPolicy`).
#[derive(Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default = "default_initial_backoff", with = "duration_secs")]
    pub initial_backoff: Duration,
    #[serde(default = "default_max_backoff", with = "duration_secs")]
    pub max_backoff: Duration,
    #[serde(default = "default_multiplier")]
    pub backoff_multiplier: f64,
    #[serde(default = "default_jitter")]
    pub jitter: JitterMode,
    #[serde(default = "default_idempotent_statuses")]
    pub retryable_status_codes_idempotent: HashSet<u16>,
    #[serde(default)]
    pub retryable_status_codes_non_idempotent: HashSet<u16>,
    #[serde(default, with = "opt_duration_secs")]
    pub per_attempt_timeout: Option<Duration>,
    #[serde(default, with = "opt_duration_secs")]
    pub overall_deadline: Option<Duration>,
    #[serde(skip)]
    pub on_retry: Option<RetryHook>,
}

fn default_jitter() -> JitterMode {
    JitterMode::Decorrelated
}

mod duration_secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(d.as_secs_f64())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let secs = f64::deserialize(d)?;
        Ok(Duration::from_secs_f64(secs.max(0.0)))
    }
}

mod opt_duration_secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Option<Duration>, s: S) -> Result<S::Ok, S::Error> {
        match d {
            Some(d) => s.serialize_f64(d.as_secs_f64()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Duration>, D::Error> {
        let opt = Option::<f64>::deserialize(d)?;
        Ok(opt.map(Duration::from_secs_f64))
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: default_max_retries(),
            initial_backoff: default_initial_backoff(),
            max_backoff: default_max_backoff(),
            backoff_multiplier: default_multiplier(),
            jitter: default_jitter(),
            retryable_status_codes_idempotent: default_idempotent_statuses(),
            retryable_status_codes_non_idempotent: HashSet::new(),
            per_attempt_timeout: None,
            overall_deadline: None,
            on_retry: None,
        }
    }
}

impl std::fmt::Debug for RetryPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RetryPolicy")
            .field("max_retries", &self.max_retries)
            .field("initial_backoff", &self.initial_backoff)
            .field("max_backoff", &self.max_backoff)
            .field("backoff_multiplier", &self.backoff_multiplier)
            .field("jitter", &self.jitter)
            .field("per_attempt_timeout", &self.per_attempt_timeout)
            .field("overall_deadline", &self.overall_deadline)
            .finish()
    }
}

impl RetryPolicy {
    /// Never retry (fast-fail).
    pub fn disabled() -> Self {
        Self {
            max_retries: 0,
            ..Self::default()
        }
    }

    /// Whether the retry wrapper must be installed.
    pub fn wraps_transport(&self) -> bool {
        self.max_retries > 0
            || self.per_attempt_timeout.is_some()
            || self.overall_deadline.is_some()
            || self.on_retry.is_some()
    }

    pub fn retryable_statuses_for(&self, method: &str) -> &HashSet<u16> {
        if is_idempotent_method(method) {
            &self.retryable_status_codes_idempotent
        } else {
            &self.retryable_status_codes_non_idempotent
        }
    }

    /// Validate numeric invariants, mirroring `__post_init__`.
    pub fn validate(&self) -> Result<(), String> {
        if self.initial_backoff.as_secs_f64() < 0.0 {
            return Err("initial_backoff must be >= 0".into());
        }
        if self.backoff_multiplier < 1.0 {
            return Err(format!(
                "backoff_multiplier must be >= 1.0, got {}",
                self.backoff_multiplier
            ));
        }
        if let Some(t) = self.per_attempt_timeout {
            if t.is_zero() {
                return Err("per_attempt_timeout must be > 0 when set".into());
            }
        }
        if let Some(t) = self.overall_deadline {
            if t.is_zero() {
                return Err("overall_deadline must be > 0 when set".into());
            }
        }
        Ok(())
    }
}
