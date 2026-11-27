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
    ApiError::new(
        StatusCode::NOT_IMPLEMENTED,
        SandboxErrorCodes::FSB_UNSUPPORTED,
        "Template management requires the kubernetes runtime.",
    )
}

impl TemplateServiceApi for UnimplementedTemplateService {
    fn create_template(&self, _r: CreateFsbTemplateRequest) -> Result<FsbTemplate, ApiError> {
        Err(not_supported())
    }
    fn list_templates(
        &self,
        _m: Option<std::collections::BTreeMap<String, String>>,
        _p: u32,
        _ps: u32,
    ) -> Result<(Vec<FsbTemplate>, u64), ApiError> {
        Err(not_supported())
    }
    fn get_template(&self, _t: &str) -> Result<FsbTemplate, ApiError> {
        Err(not_supported())
    }
    fn delete_template(&self, _t: &str) -> Result<(), ApiError> {
        Err(not_supported())
    }
}

static TEMPLATE_SERVICE: OnceLock<Arc<dyn TemplateServiceApi>> = OnceLock::new();

fn template_service() -> &'static Arc<dyn TemplateServiceApi> {
    TEMPLATE_SERVICE.get_or_init(|| Arc::new(UnimplementedTemplateService))
}

pub fn close_template_service() {
    if let Some(service) = TEMPLATE_SERVICE.get() {
        service.close();
    }
}

fn total_pages(total_items: u64, page_size: u32) -> u64 {
    if page_size == 0 {
        0
    } else {
        (total_items + page_size as u64 - 1) / page_size as u64
    }
}

pub async fn create_template(
    Json(request): Json<CreateFsbTemplateRequest>,
) -> Result<(StatusCode, Json<FsbTemplate>), ApiError> {
    let template = template_service().create_template(request)?;
    Ok((StatusCode::CREATED, Json(template)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListTemplatesQuery {
    #[serde(default = "default_page")]
    page: u32,
    #[serde(default = "default_page_size")]
    page_size: u32,
    #[serde(default)]
    metadata: Option<String>,
}

fn default_page() -> u32 {
    1
}
fn default_page_size() -> u32 {
    20
}

pub async fn list_templates(
    Query(q): Query<ListTemplatesQuery>,
) -> Result<Json<ListFsbTemplatesResponse>, ApiError> {
    let metadata = q.metadata.as_deref().filter(|m| !m.is_empty()).map(|m| {
        m.split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let (items, total_items) = template_service().list_templates(metadata, q.page, q.page_size)?;
    let pages = total_pages(total_items, q.page_size);
    Ok(Json(ListFsbTemplatesResponse {
        items,
        pagination: PaginationInfo {
            page: q.page,
            page_size: q.page_size,
            total_items,
            total_pages: pages,
            has_next_page: (q.page as u64) < pages,
        },
    }))
}

pub async fn get_template(Path(template_id): Path<String>) -> Result<Json<FsbTemplate>, ApiError> {
    Ok(Json(template_service().get_template(&template_id)?))
}

pub async fn delete_template(Path(template_id): Path<String>) -> Result<StatusCode, ApiError> {
    template_service().delete_template(&template_id)?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> Router {
    Router::new()
        .route("/templates", get(list_templates).post(create_template))
        .route(
            "/templates/:template_id",
            get(get_template).delete(delete_template),
        )
}
