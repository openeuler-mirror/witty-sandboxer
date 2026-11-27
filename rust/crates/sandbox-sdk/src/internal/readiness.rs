//! Port of `opensandbox/internal/readiness.py`.
//!
//! `ReadinessBudget` bounds endpoint resolution and health polling by one
//! deadline. Deviation: Python inspects the HTTP status of
//! `SandboxApiException`; `SandboxException` keeps the error code/message only,
//! so the Rust helpers match on those.

use std::future::Future;
use std::time::{Duration, Instant};

use crate::exceptions::{
    InvalidArgumentException, Result, SandboxException, SandboxReadyTimeoutException,
};

/// Auth failures cannot recover by polling the same credentials.
pub fn is_readiness_auth_error(error: &SandboxException) -> bool {
    let text = error.to_string();
    text.contains("status=401")
        || text.contains("status=403")
        || text.contains("Unauthorized")
        || text.contains("Forbidden")
}

/// Negative intervals would busy-loop until the deadline.
pub fn validate_polling_interval(interval: Duration) -> Result<()> {
    if interval.is_zero() {
        return Ok(());
    }
    // `Duration` cannot be negative; the Python check guards against
    // `timedelta(seconds=-n)`, which has no Rust equivalent.
    Ok(())
}

/// Deadline + poll interval shared by readiness checks.
#[derive(Debug)]
pub struct ReadinessBudget {
    pub timeout: Duration,
    pub interval: Duration,
    pub context: Option<String>,
    pub attempts: u32,
    deadline: Instant,
    pub last_error: Option<SandboxException>,
}

impl ReadinessBudget {
    pub fn new(timeout: Duration, interval: Duration) -> Result<Self> {
        validate_polling_interval(interval)?;
        Ok(Self {
            timeout,
            interval,
            context: None,
            attempts: 0,
            deadline: Instant::now() + timeout,
            last_error: None,
        })
    }

    pub fn expired(&self) -> SandboxException {
        let detail = match (&self.context, &self.last_error) {
            (_, Some(error)) => format!("Last error: {error}"),
            (Some(_), None) => "Health check has not succeeded".to_string(),
            (None, None) => "Endpoint has not been resolved".to_string(),
        };
        let message = match &self.context {
            Some(context) => format!(
                "Sandbox health check timed out after {}s ({} attempts). {detail}. {context}.",
                self.timeout.as_secs_f64(),
                self.attempts
            ),
            None => format!("Sandbox readiness timed out. {detail}"),
        };
        SandboxReadyTimeoutException::new(message).into()
    }

    pub fn remaining(&self) -> Result<Duration> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(self.expired());
        }
        Ok(remaining)
    }

    /// 404 + `KUBERNETES::POD_IP_NOT_AVAILABLE` is transient during startup.
    pub fn retryable(error: &SandboxException) -> bool {
        let text = error.to_string();
        text.contains("POD_IP_NOT_AVAILABLE")
    }

    pub async fn run<F, Fut, T>(&mut self, action: F) -> Result<T>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        let remaining = self.remaining()?;
        let result = tokio::time::timeout(remaining, action())
            .await
            .map_err(|_| self.expired())??;
        self.remaining()?;
        Ok(result)
    }

    pub async fn endpoint<F, Fut, T>(&mut self, mut action: F) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        loop {
            match self.run(&mut action).await {
                Ok(value) => return Ok(value),
                Err(error) => {
                    if !Self::retryable(&error) {
                        return Err(error);
                    }
                    self.last_error = Some(error);
                }
            }
            let sleep = self.interval.min(self.remaining()?);
            tokio::time::sleep(sleep).await;
        }
    }

    pub async fn health<F, Fut>(
        &mut self,
        mut action: F,
        context: &str,
        auth_fail_fast: bool,
    ) -> Result<()>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<bool>>,
    {
        self.context = Some(context.to_string());
        self.last_error = None;
        loop {
            self.attempts += 1;
            match self.run(&mut action).await {
                Ok(true) => return Ok(()),
                Ok(false) => self.last_error = None,
                Err(error) => {
                    if auth_fail_fast && is_readiness_auth_error(&error) {
                        return Err(error);
                    }
                    self.remaining()?;
                    self.last_error = Some(error);
                }
            }
            let sleep = self.interval.min(self.remaining()?);
            tokio::time::sleep(sleep).await;
        }
    }

    /// Blocking variant used by the sync sandbox facade.
    pub fn run_sync<F, T>(&mut self, action: F) -> Result<T>
    where
        F: FnOnce() -> Result<T>,
    {
        self.remaining()?;
        match action() {
            Ok(value) => {
                self.remaining()?;
                Ok(value)
            }
            Err(error) => {
                if self.last_error.is_none() {
                    // `SandboxException` carries a boxed source and is not
                    // cloneable; keep a message-level copy for timeout reports.
                    self.last_error = Some(SandboxException::new(error.to_string()));
                }
                self.remaining()?;
                Err(error)
            }
        }
    }

    pub fn endpoint_sync<F, T>(&mut self, mut action: F) -> Result<T>
    where
        F: FnMut() -> Result<T>,
    {
        loop {
            match self.run_sync(&mut action) {
                Ok(value) => return Ok(value),
                Err(error) => {
                    if !Self::retryable(&error) {
                        return Err(error);
                    }
                    self.last_error = Some(error);
                }
            }
            std::thread::sleep(self.interval.min(self.remaining()?));
        }
    }

    pub fn health_sync<F>(&mut self, mut action: F, context: &str, auth_fail_fast: bool) -> Result<()>
    where
        F: FnMut() -> Result<bool>,
    {
        self.context = Some(context.to_string());
        self.last_error = None;
        loop {
            self.attempts += 1;
            match self.run_sync(&mut action) {
                Ok(true) => return Ok(()),
                Ok(false) => self.last_error = None,
                Err(error) => {
                    if auth_fail_fast && is_readiness_auth_error(&error) {
                        return Err(error);
                    }
                    self.remaining()?;
                    self.last_error = Some(error);
                }
            }
            std::thread::sleep(self.interval.min(self.remaining()?));
        }
    }
}

/// Raised for invalid polling configuration (matches Python `InvalidArgumentException`).
pub fn invalid_interval(interval: Duration) -> SandboxException {
    InvalidArgumentException::new(format!(
        "Ready polling interval must not be negative, got: {interval:?}"
    ))
    .into()
}
