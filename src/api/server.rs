// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Alexander Galay <alexander.galay@proton.me>

use crate::state::SharedState;
use crate::error::JsonResult;
use ephemeria_core::dto::api::*;

use axum::{
    extract::State,
    response::Json,
};

#[tracing::instrument(name = "get_manifest", skip(state))]
pub async fn manifest(State(state): State<SharedState>) -> JsonResult<ManifestResponse> {
    Ok(Json(state.manifest.clone()))
}
