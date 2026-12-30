// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Alexander Galay <alexander.galay@proton.me>

use crate::config::Config;
use ephemeria_core::dto::ManifestResponse;
use std::sync::Arc;

#[derive(Debug)]
pub struct ServiceState {
    pub config: Config,
    pub manifest: ManifestResponse,
}

pub type SharedState = Arc<ServiceState>;
