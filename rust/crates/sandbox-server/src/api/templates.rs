//! fsb template management routes (`api/templates.py`).
//!
//! Templates project onto SandboxTemplate CRDs on the Kubernetes runtime.

use std::sync::{Arc, OnceLock};

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreateFsbTemplateRequest, FsbTemplate, ListFsbTemplatesResponse, PaginationInfo,
};
use crate::services::constants::SandboxErrorCodes;

pub trait TemplateServiceApi: Send + Sync {
    fn create_template(
        &self,
        request: CreateFsbTemplateRequest,
    ) -> Result<FsbTemplate, ApiError>;
    fn list_templates(
        &self,
        metadata: Option<std::collections::BTreeMap<String, String>>,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<FsbTemplate>, u64), ApiError>;
    fn get_template(&self, template_id: &str) -> Result<FsbTemplate, ApiError>;
    fn delete_template(&self, template_id: &str) -> Result<(), ApiError>;
    fn start_background_sync(&self) {}
    fn close(&self) {}
}

pub struct UnimplementedTemplateService;

fn not_supported() -> ApiError {
