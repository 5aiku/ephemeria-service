// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Alexander Galay <alexander.galay@proton.me>

use crate::config::SeasonManifest;
use crate::error::{Result, ServiceError};
use ephemeria_core::dto::{ManifestResponse, PackFile};
use sha2::Sha256;
use tracing::{debug, info, warn};
use axum::http::{HeaderValue, Uri};
use sha1::{Sha1, Digest};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

pub fn load_season(season_path: &Path) -> Result<SeasonManifest> {
    let manifest_path = season_path.join("season.toml");
    let manifest_content = fs::read_to_string(&manifest_path)?;

    let season_manifest: SeasonManifest = toml::from_str(&manifest_content)?;

    info!("Season manifest loaded");
    debug!("{:?}", season_manifest);

    Ok(season_manifest)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn build_manifest(root: &Path) -> Result<ManifestResponse> {
    let season = load_season(root)?;
    let (mods_hash, files) = inspect_mods(&root.join("mods"))?;
    let pack_revision = if season.season_id.is_some() {
        let payload = serde_json::to_vec(&(
            &season.game_version,
            &season.java_version,
            &season.mod_loader,
            &season.loader_version,
            &files,
        )).map_err(|err| ServiceError::Parse(err.to_string()))?;
        Some(hex(&Sha256::digest(payload)))
    } else {
        None
    };
    let manifest = ManifestResponse {
        files: season.season_id.as_ref().map(|_| files),
        season_id: season.season_id,
        pack_revision,
        loader_version: season.loader_version,
        season_name: season.name,
        season_description: season.description,
        game_version: season.game_version,
        java_version: season.java_version,
        mod_loader: season.mod_loader,
        mods_hash,
        server_ip: season.server_ip,
        server_port: season.server_port,
    };
    manifest.validate().map_err(|err| ServiceError::Parse(format!("{err:?}")))?;
    Ok(manifest)
}

fn inspect_mods(dir: &Path) -> Result<(Option<String>, Vec<PackFile>)> {
    match fs::symlink_metadata(dir) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok((None, vec![])),
        Err(err) => return Err(err.into()),
        Ok(meta) if !meta.is_dir() => return Err(ServiceError::Parse("invalid mods directory".into())),
        Ok(_) => {}
    }
    let mut entries = fs::read_dir(dir)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    let mut files = Vec::new();
    let mut combined = Sha1::new();
    for entry in entries {
        let path = entry.path();
        if path.extension().is_none_or(|ext| ext != "jar") {
            continue;
        }
        let name = entry.file_name().into_string()
            .map_err(|_| ServiceError::Parse("non-UTF8 mod name".into()))?;
        if !entry.file_type()?.is_file() {
            return Err(ServiceError::Parse(format!("invalid mod: {name}")));
        }
        let mut file = File::open(path)?;
        let mut legacy = Sha1::new();
        let mut strong = Sha256::new();
        let mut size = 0;
        let mut buffer = [0; 65536];
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 { break; }
            legacy.update(&buffer[..count]);
            strong.update(&buffer[..count]);
            size += count as u64;
        }
        combined.update(hex(&legacy.finalize()));
        files.push(PackFile {
            path: format!("mods/{name}"),
            size,
            sha256: hex(&strong.finalize()),
        });
    }
    let hash = (!files.is_empty()).then(|| hex(&combined.finalize()));
    Ok((hash, files))
}

pub async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Recieved Ctrl + C event, shutting down the server..."),
        _ = terminate => info!("Recieved SIGTERM, shutting down the server..."),
    }
}

pub fn validate_origin(origin_str: &str) -> Option<HeaderValue> {
    let uri = origin_str.parse::<Uri>().ok()?;

    let is_valid = uri.scheme().is_some()
        && uri.authority().is_some()
        && (uri.path() == "" || uri.path() == "/");

    if is_valid {
        origin_str.parse::<HeaderValue>().ok()
    } else {
        warn!(
            "Invalid CORS origin format: '{}')",
            origin_str
        );
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_tracks_content_independently_of_season_and_text() {
        let root = std::env::temp_dir().join(format!("ephemeria-manifest-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let config = root.join("season.toml");
        let legacy = r#"
name = "Тестовый сезон"
description = "Два мода"
game_version = "1.20.1"
java_version = "17"
mod_loader = "forge"
server_ip = "mc.example.org"
server_port = 25565
"#;
        fs::write(&config, legacy).unwrap();
        assert_eq!(build_manifest(&root).unwrap().files, None);
        let season = format!("{legacy}season_id = 'forest'\nloader_version = '47.2.0'");
        fs::write(&config, &season).unwrap();
        assert_eq!(build_manifest(&root).unwrap().files, Some(vec![]));
        let mods = root.join("mods");
        fs::create_dir(&mods).unwrap();
        fs::write(mods.join("b.jar"), "beta").unwrap();
        fs::write(mods.join("a.jar"), "alpha").unwrap();
        let pack = build_manifest(&root).unwrap();
        let fixture = include_str!("../tests/fixtures/manifest-pack.json");
        assert_eq!(pack, serde_json::from_str(fixture).unwrap());
        fs::write(&config, season.replace("Два мода", "Описание")).unwrap();
        assert_eq!(pack.pack_key(), build_manifest(&root).unwrap().pack_key());
        fs::write(&config, season.replace("forest", "islands")).unwrap();
        let second = build_manifest(&root).unwrap();
        assert_ne!(pack.pack_key(), second.pack_key());
        assert_eq!(pack.pack_revision, second.pack_revision);
        fs::write(mods.join("a.jar"), "changed").unwrap();
        assert_ne!(pack.pack_revision, build_manifest(&root).unwrap().pack_revision);
        fs::remove_dir_all(&root).unwrap();
    }
}
