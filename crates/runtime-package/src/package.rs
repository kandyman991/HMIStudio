//! Deterministic format-1 (unsigned) and format-2 (signed) `.hmipkg` serializer.
//!
//! Produces single-disk ordinary ZIP archives with fixed DOS timestamp
//! `1980-01-01 00:00:00`, canonical entry order (`manifest.json`, `project.json`,
//! `runtime.json`, and `signature.json` for format 2), 4-space pretty-printed
//! `manifest.json`, and exact `packageId` digests matching HMI Forge format 1/2.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Write};

use hmi_legacy_import::package::{
    decode_runtime_package, decode_runtime_package_for_verification, MAX_PACKAGE_BYTES,
};
use hmi_legacy_import::raster::{decode_bounded_raster_checked, RasterLimits};
use hmi_legacy_import::MAX_INPUT_BYTES;
use hmi_project_model::model::v2::CommandKind;
use hmi_project_model::model::{DataType, DriverKind, ResourceKind};
use hmi_project_model::{save_project, Project, CURRENT_SCHEMA_VERSION};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::compiler::{quarantine_allows, CompileMode, CompiledProject};
use crate::signing::{verify_manifest_signature, ManifestSigner, PackageSignature, SigningError};

const MANIFEST_ENTRY: &str = "manifest.json";
const PROJECT_ENTRY: &str = "project.json";
const RUNTIME_ENTRY: &str = "runtime.json";
const SIGNATURE_ENTRY: &str = "signature.json";
const MAX_METADATA_BYTES: usize = 64 * 1024;

/// Package wire format version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageFormat {
    /// Format 1: unsigned package (`manifest.json`, `project.json`, `runtime.json`).
    Format1Unsigned,
    /// Format 2: signed package (`manifest.json`, `project.json`, `runtime.json`, `signature.json`).
    Format2Signed,
    /// Format 3: canonical schema-v2 package (`manifest.json`, canonical `project.json`, `runtime.json`, optional `signature.json`).
    Format3Canonical,
}

/// ZIP compression method for package entries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Compression {
    /// Standard DEFLATE compression (default, matching `ZipOutputStream`).
    #[default]
    Deflated,
    /// Uncompressed STORED entries.
    Stored,
}

/// Legacy runtime data-source mode serialized into `runtime.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuntimeValues {
    /// Isolated simulated runtime values (requires no production approval per D-004).
    Simulated,
    /// Live external PLC/OPC UA values (requires declared external source + mapping).
    Live,
}

/// Legacy `runtime.json` payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeSettings {
    pub values: RuntimeValues,
    pub full_screen: bool,
    pub status_bar: bool,
    pub keep_screen_on: bool,
}

impl Default for RuntimeSettings {
    fn default() -> Self {
        Self {
            values: RuntimeValues::Simulated,
            full_screen: true,
            status_bar: true,
            keep_screen_on: true,
        }
    }
}

/// One integrity-checked file entry inside `manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u32,
}

/// Canonical `manifest.json` wire model (field order matches HMI Forge format 1/2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PackageManifest {
    pub format: u32,
    pub package_id: String,
    pub project_name: String,
    pub version: String,
    pub schema_version: u32,
    pub created_at_ms: i64,
    pub created_by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup_screen: Option<String>,
    pub files: Vec<ManifestFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_key_id: Option<String>,
}

/// Metadata required to build an unsigned format-1 runtime package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedPackageMeta {
    pub version: String,
    pub created_at_ms: i64,
    pub created_by: String,
}

/// Metadata required to build a signed format-2 runtime package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedPackageMeta {
    pub version: String,
    pub created_at_ms: i64,
    pub created_by: String,
    /// Strictly positive monotonic deployment sequence number (`> 0`).
    pub sequence: i64,
}

/// Deterministic built package artifact and its exact wire components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltPackage {
    format: PackageFormat,
    package_id: String,
    archive_sha256: String,
    manifest_json: Vec<u8>,
    runtime_json: Vec<u8>,
    signature_json: Option<Vec<u8>>,
    archive_bytes: Vec<u8>,
}

impl BuiltPackage {
    pub fn format(&self) -> PackageFormat {
        self.format
    }

    pub fn package_id(&self) -> &str {
        &self.package_id
    }

    pub fn archive_sha256(&self) -> &str {
        &self.archive_sha256
    }

    pub fn manifest_json(&self) -> &[u8] {
        &self.manifest_json
    }

    pub fn runtime_json(&self) -> &[u8] {
        &self.runtime_json
    }

    pub fn signature_json(&self) -> Option<&[u8]> {
        self.signature_json.as_deref()
    }

    pub fn archive_bytes(&self) -> &[u8] {
        &self.archive_bytes
    }
}

/// Verified format-2 archive summary returned by [`verify_signed_package_archive`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPackageSummary {
    pub package_id: String,
    pub archive_sha256: String,
    pub schema_version: u32,
    pub sequence: i64,
    pub publisher_key_id: String,
}

/// Fail-closed package build and verification errors.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PackageBuildError {
    #[error("quarantined format-3 project requires explicit simulation opt-in")]
    QuarantinedProjectRefused,
    #[error("invalid write policy: {0}")]
    InvalidWritePolicy(&'static str),
    #[error("invalid or unsafe embedded resource: {0}")]
    InvalidResource(&'static str),
    #[error("project payload exceeds maximum package input size")]
    SizeLimit,
    #[error("project payload is not valid legacy HmiProject JSON")]
    InvalidProjectJson,
    #[error("invalid package metadata: {0}")]
    InvalidMetadata(&'static str),
    #[error("LIVE runtime settings require at least one valid external source mapping")]
    LiveMappingRequired,
    #[error("runtime settings do not match the validated project compile mode")]
    CompileModeMismatch,
    #[error("manifest or runtime metadata serialization failed")]
    SerializationFailed,
    #[error("signing failed: {0}")]
    Signing(#[from] SigningError),
    #[error("ZIP archive assembly failed")]
    ArchiveWriteFailed,
    #[error("assembled archive failed self-verification: {0}")]
    SelfVerificationFailed(String),
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn format_json_4space<T: Serialize>(value: &T) -> Result<Vec<u8>, PackageBuildError> {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
    value
        .serialize(&mut ser)
        .map_err(|_| PackageBuildError::SerializationFailed)?;
    if out.len() > MAX_METADATA_BYTES {
        return Err(PackageBuildError::SizeLimit);
    }
    Ok(out)
}

struct ExtractedProjectInfo {
    project_name: String,
    schema_version: u32,
    startup_screen: Option<String>,
    has_live_mapping: bool,
}

fn inspect_project_json(project_json: &[u8]) -> Result<ExtractedProjectInfo, PackageBuildError> {
    if project_json.is_empty() || project_json.len() > MAX_INPUT_BYTES {
        return Err(PackageBuildError::SizeLimit);
    }
    let _ = std::str::from_utf8(project_json).map_err(|_| PackageBuildError::InvalidProjectJson)?;
    let value: Value =
        serde_json::from_slice(project_json).map_err(|_| PackageBuildError::InvalidProjectJson)?;
    let schema_version = value
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| (1..=10).contains(v))
        .ok_or(PackageBuildError::InvalidProjectJson)?;
    let project_name = value
        .get("metadata")
        .and_then(|m| m.get("name"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or(PackageBuildError::InvalidProjectJson)?
        .to_owned();
    let screens = value
        .get("screens")
        .and_then(Value::as_object)
        .ok_or(PackageBuildError::InvalidProjectJson)?;
    let default_screen = value
        .get("metadata")
        .and_then(|m| m.get("defaultScreenId"))
        .and_then(Value::as_str)
        .filter(|id| screens.contains_key(*id));
    let order_first = value
        .get("screenOrder")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .find(|id| screens.contains_key(*id))
        });
    let fallback_first = screens
        .keys()
        .find(|id| !id.starts_with("definition:"))
        .map(String::as_str);
    let startup_screen = default_screen
        .or(order_first)
        .or(fallback_first)
        .map(str::to_owned);

    let has_live_mapping = match (
        value.get("externalSources").and_then(Value::as_object),
        value.get("variables").and_then(Value::as_object),
        value.get("externalMappings").and_then(Value::as_object),
    ) {
        (Some(sources), Some(variables), Some(mappings)) => mappings.values().any(|m| {
            m.get("sourceId")
                .and_then(Value::as_str)
                .is_some_and(|id| sources.contains_key(id))
                && m.get("internalVariableId")
                    .and_then(Value::as_str)
                    .is_some_and(|id| variables.contains_key(id))
        }),
        _ => false,
    };

    Ok(ExtractedProjectInfo {
        project_name,
        schema_version,
        startup_screen,
        has_live_mapping,
    })
}

fn validate_common_meta(
    version: &str,
    created_at_ms: i64,
    created_by: &str,
) -> Result<(), PackageBuildError> {
    if version.trim().is_empty() || version.encode_utf16().count() > 40 {
        return Err(PackageBuildError::InvalidMetadata(
            "version must be 1-40 non-blank characters",
        ));
    }
    if created_at_ms < 0 {
        return Err(PackageBuildError::InvalidMetadata(
            "createdAtMs must be non-negative",
        ));
    }
    if created_by.trim().is_empty() {
        return Err(PackageBuildError::InvalidMetadata(
            "createdBy must be non-empty",
        ));
    }
    Ok(())
}

fn write_deterministic_zip(
    entries: &[(&str, &[u8])],
    compression: Compression,
) -> Result<Vec<u8>, PackageBuildError> {
    let method = match compression {
        Compression::Deflated => CompressionMethod::Deflated,
        Compression::Stored => CompressionMethod::Stored,
    };
    let fixed_epoch = DateTime::from_date_and_time(1980, 1, 1, 0, 0, 0)
        .map_err(|_| PackageBuildError::ArchiveWriteFailed)?;
    let options = SimpleFileOptions::default()
        .compression_method(method)
        .last_modified_time(fixed_epoch)
        .large_file(false);

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        for &(name, bytes) in entries {
            writer
                .start_file(name, options)
                .map_err(|_| PackageBuildError::ArchiveWriteFailed)?;
            writer
                .write_all(bytes)
                .map_err(|_| PackageBuildError::ArchiveWriteFailed)?;
        }
        writer
            .finish()
            .map_err(|_| PackageBuildError::ArchiveWriteFailed)?;
    }
    let archive = cursor.into_inner();
    if archive.len() > MAX_PACKAGE_BYTES {
        return Err(PackageBuildError::SizeLimit);
    }
    Ok(archive)
}

/// Build a deterministic format-1 (unsigned) `.hmipkg` runtime package.
pub fn build_unsigned_package(
    project: &CompiledProject,
    settings: RuntimeSettings,
    meta: UnsignedPackageMeta,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_compile_mode(project, settings.values)?;
    build_unsigned_bytes(project.project_json(), settings, meta, compression)
}

fn validate_compile_mode(
    project: &CompiledProject,
    values: RuntimeValues,
) -> Result<(), PackageBuildError> {
    let expected = match project.mode() {
        CompileMode::DevelopmentSimulation => RuntimeValues::Simulated,
        CompileMode::ProductionLive => RuntimeValues::Live,
    };
    if values != expected {
        return Err(PackageBuildError::CompileModeMismatch);
    }
    Ok(())
}

fn build_unsigned_bytes(
    project_json: &[u8],
    settings: RuntimeSettings,
    meta: UnsignedPackageMeta,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_common_meta(&meta.version, meta.created_at_ms, &meta.created_by)?;
    let info = inspect_project_json(project_json)?;
    if settings.values == RuntimeValues::Live && !info.has_live_mapping {
        return Err(PackageBuildError::LiveMappingRequired);
    }

    let runtime_json = format_json_4space(&settings)?;
    let project_sha = sha256_hex(project_json);
    let runtime_sha = sha256_hex(&runtime_json);
    let project_size =
        u32::try_from(project_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;
    let runtime_size =
        u32::try_from(runtime_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;

    let package_id = sha256_hex(
        format!(
            "{PROJECT_ENTRY}:{project_sha}:{project_size}\n{RUNTIME_ENTRY}:{runtime_sha}:{runtime_size}"
        )
        .as_bytes(),
    );
    let manifest = PackageManifest {
        format: 1,
        package_id: package_id.clone(),
        project_name: info.project_name,
        version: meta.version.trim().to_owned(),
        schema_version: info.schema_version,
        created_at_ms: meta.created_at_ms,
        created_by: meta.created_by,
        startup_screen: info.startup_screen,
        files: vec![
            ManifestFile {
                path: PROJECT_ENTRY.to_owned(),
                sha256: project_sha,
                size_bytes: project_size,
            },
            ManifestFile {
                path: RUNTIME_ENTRY.to_owned(),
                sha256: runtime_sha,
                size_bytes: runtime_size,
            },
        ],
        sequence: None,
        publisher_key_id: None,
    };
    let manifest_json = format_json_4space(&manifest)?;
    let archive_bytes = write_deterministic_zip(
        &[
            (MANIFEST_ENTRY, &manifest_json),
            (PROJECT_ENTRY, project_json),
            (RUNTIME_ENTRY, &runtime_json),
        ],
        compression,
    )?;

    // Self-verify against the strict independent transport decoder.
    let decoded = decode_runtime_package(&archive_bytes)
        .map_err(|e| PackageBuildError::SelfVerificationFailed(format!("{e:?}")))?;
    if decoded.package_id() != package_id || decoded.project_bytes() != project_json {
        return Err(PackageBuildError::SelfVerificationFailed(
            "decoded identity or project bytes diverged".into(),
        ));
    }

    Ok(BuiltPackage {
        format: PackageFormat::Format1Unsigned,
        package_id,
        archive_sha256: sha256_hex(&archive_bytes),
        manifest_json,
        runtime_json,
        signature_json: None,
        archive_bytes,
    })
}

/// Build a deterministic format-2 (signed) `.hmipkg` runtime package.
///
/// The `packageId` is the SHA-256 of the canonical 4-space `manifest.json` with
/// `packageId: ""`, and `signer` signs the finalized `manifest.json` bytes.
pub fn build_signed_package(
    project: &CompiledProject,
    settings: RuntimeSettings,
    meta: SignedPackageMeta,
    signer: &dyn ManifestSigner,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_compile_mode(project, settings.values)?;
    build_signed_bytes(project.project_json(), settings, meta, signer, compression)
}

fn build_signed_bytes(
    project_json: &[u8],
    settings: RuntimeSettings,
    meta: SignedPackageMeta,
    signer: &dyn ManifestSigner,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_common_meta(&meta.version, meta.created_at_ms, &meta.created_by)?;
    if meta.sequence <= 0 {
        return Err(PackageBuildError::InvalidMetadata(
            "format-2 sequence must be > 0",
        ));
    }
    let key_id = signer.key_id();
    if key_id.trim().is_empty() {
        return Err(PackageBuildError::Signing(SigningError::InvalidKeyId));
    }
    let info = inspect_project_json(project_json)?;
    if settings.values == RuntimeValues::Live && !info.has_live_mapping {
        return Err(PackageBuildError::LiveMappingRequired);
    }

    let runtime_json = format_json_4space(&settings)?;
    let project_sha = sha256_hex(project_json);
    let runtime_sha = sha256_hex(&runtime_json);
    let project_size =
        u32::try_from(project_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;
    let runtime_size =
        u32::try_from(runtime_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;

    let mut manifest = PackageManifest {
        format: 2,
        package_id: String::new(),
        project_name: info.project_name,
        version: meta.version.trim().to_owned(),
        schema_version: info.schema_version,
        created_at_ms: meta.created_at_ms,
        created_by: meta.created_by,
        startup_screen: info.startup_screen,
        files: vec![
            ManifestFile {
                path: PROJECT_ENTRY.to_owned(),
                sha256: project_sha,
                size_bytes: project_size,
            },
            ManifestFile {
                path: RUNTIME_ENTRY.to_owned(),
                sha256: runtime_sha,
                size_bytes: runtime_size,
            },
        ],
        sequence: Some(meta.sequence),
        publisher_key_id: Some(key_id.to_owned()),
    };

    // Format 2 packageId = SHA-256 of canonical 4-space manifest with blank packageId.
    let canonical_blank = format_json_4space(&manifest)?;
    let package_id = sha256_hex(&canonical_blank);
    manifest.package_id = package_id.clone();
    let manifest_json = format_json_4space(&manifest)?;

    let signature = signer.sign_manifest(&manifest_json)?;
    if signature.key_id != key_id {
        return Err(PackageBuildError::Signing(SigningError::KeyIdMismatch));
    }
    let signature_json = format_json_4space(&signature)?;

    let archive_bytes = write_deterministic_zip(
        &[
            (MANIFEST_ENTRY, &manifest_json),
            (PROJECT_ENTRY, project_json),
            (RUNTIME_ENTRY, &runtime_json),
            (SIGNATURE_ENTRY, &signature_json),
        ],
        compression,
    )?;

    // Self-verify against the strict independent transport decoder.
    let decoded = decode_runtime_package(&archive_bytes)
        .map_err(|e| PackageBuildError::SelfVerificationFailed(format!("{e:?}")))?;
    if decoded.package_id() != package_id || decoded.project_bytes() != project_json {
        return Err(PackageBuildError::SelfVerificationFailed(
            "decoded identity or project bytes diverged".into(),
        ));
    }

    Ok(BuiltPackage {
        format: PackageFormat::Format2Signed,
        package_id,
        archive_sha256: sha256_hex(&archive_bytes),
        manifest_json,
        runtime_json,
        signature_json: Some(signature_json),
        archive_bytes,
    })
}

/// Strictly decode a signed format-2/3 archive AND cryptographically verify its Ed25519
/// `signature.json` over the exact `manifest.json` bytes inside the ZIP.
pub fn verify_signed_package_archive(
    archive_bytes: &[u8],
    public_key_bytes: &[u8; 32],
    expected_key_id: &str,
) -> Result<VerifiedPackageSummary, PackageBuildError> {
    let decoded = decode_runtime_package_for_verification(archive_bytes)
        .map_err(|e| PackageBuildError::SelfVerificationFailed(format!("{e:?}")))?;
    let (manifest_bytes, signature_bytes) = decoded
        .signed_entries()
        .ok_or_else(|| PackageBuildError::SelfVerificationFailed("archive is not signed".into()))?;
    let manifest: PackageManifest = serde_json::from_slice(manifest_bytes)
        .map_err(|_| PackageBuildError::SelfVerificationFailed("invalid manifest".into()))?;
    let sequence = manifest
        .sequence
        .filter(|&s| s > 0)
        .ok_or_else(|| PackageBuildError::SelfVerificationFailed("missing sequence".into()))?;
    let publisher_key_id = manifest
        .publisher_key_id
        .ok_or_else(|| PackageBuildError::SelfVerificationFailed("missing keyId".into()))?;
    if publisher_key_id != expected_key_id {
        return Err(PackageBuildError::Signing(SigningError::KeyIdMismatch));
    }
    let signature: PackageSignature = serde_json::from_slice(signature_bytes)
        .map_err(|_| PackageBuildError::SelfVerificationFailed("invalid signature json".into()))?;
    verify_manifest_signature(
        public_key_bytes,
        expected_key_id,
        manifest_bytes,
        &signature,
    )?;

    Ok(VerifiedPackageSummary {
        package_id: decoded.package_id().to_owned(),
        archive_sha256: decoded.archive_sha256().to_owned(),
        schema_version: decoded.manifest_schema_version(),
        sequence,
        publisher_key_id,
    })
}

const MAX_FORMAT3_ASSETS: usize = 28;

fn is_exact_binary64_i64(v: i64) -> bool {
    if v == 0 {
        return true;
    }
    let mag = v.unsigned_abs();
    let msb = 63 - mag.leading_zeros();
    let lsb = mag.trailing_zeros();
    msb - lsb < 53
}

fn validate_canonical_write_policies(project: &Project) -> Result<(), PackageBuildError> {
    let tag_types: BTreeMap<&str, &DataType> = project
        .tags
        .iter()
        .map(|t| (t.id.as_str(), &t.data_type))
        .collect();
    for wp in &project.v2.industrial.tags {
        match wp.command {
            CommandKind::Momentary => {
                if let Some(ms) = wp.pulse_ms {
                    if !(100..=5_000).contains(&ms) {
                        return Err(PackageBuildError::InvalidWritePolicy(
                            "momentary pulseMs must be in 100..=5000",
                        ));
                    }
                }
                if wp.limits.min.is_some() || wp.limits.max.is_some() || wp.limits.step.is_some() {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "momentary command must not declare setpoint limits",
                    ));
                }
            }
            CommandKind::Maintained => {
                if !wp.confirmation_required {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "maintained command requires confirmation",
                    ));
                }
                if wp.pulse_ms.is_some() {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "maintained command must not declare pulseMs",
                    ));
                }
            }
            CommandKind::Setpoint => {
                if !wp.confirmation_required {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "setpoint command requires confirmation",
                    ));
                }
                if wp.pulse_ms.is_some() {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "setpoint command must not declare pulseMs",
                    ));
                }
                let (Some(min_n), Some(max_n)) = (&wp.limits.min, &wp.limits.max) else {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "setpoint command requires both min and max limits",
                    ));
                };
                let (Some(min_f), Some(max_f)) = (min_n.as_f64(), max_n.as_f64()) else {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "setpoint limits must be finite numbers",
                    ));
                };
                if !min_f.is_finite() || !max_f.is_finite() || min_f >= max_f {
                    return Err(PackageBuildError::InvalidWritePolicy(
                        "setpoint limits must satisfy min < max",
                    ));
                }
                if let Some(step_n) = &wp.limits.step {
                    let Some(step_f) = step_n.as_f64() else {
                        return Err(PackageBuildError::InvalidWritePolicy(
                            "setpoint step must be finite",
                        ));
                    };
                    if !step_f.is_finite() || step_f <= 0.0 {
                        return Err(PackageBuildError::InvalidWritePolicy(
                            "setpoint step must be > 0",
                        ));
                    }
                }
                if matches!(tag_types.get(wp.tag.as_str()), Some(DataType::Int64)) {
                    for num in [Some(min_n), Some(max_n), wp.limits.step.as_ref()]
                        .into_iter()
                        .flatten()
                    {
                        if let Some(iv) = num.as_i64() {
                            if !is_exact_binary64_i64(iv) {
                                return Err(PackageBuildError::InvalidWritePolicy(
                                    "INT64 setpoint limit is not exact in IEEE 754 binary64",
                                ));
                            }
                        } else {
                            return Err(PackageBuildError::InvalidWritePolicy(
                                "INT64 setpoint limit must be a 64-bit integer",
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn has_valid_canonical_live_mapping(project: &Project) -> bool {
    let conn_ids: BTreeSet<&str> = project
        .connections
        .iter()
        .filter(|c| {
            matches!(
                c.driver,
                DriverKind::OpcUa | DriverKind::SiemensS7 | DriverKind::Simulator
            )
        })
        .map(|c| c.id.as_str())
        .collect();
    project.tags.iter().any(|t| {
        t.connection
            .as_ref()
            .is_some_and(|cid| conn_ids.contains(cid.as_str()))
    })
}

fn validate_safe_svg(bytes: &[u8]) -> Result<(), PackageBuildError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| PackageBuildError::InvalidResource("SVG must be valid UTF-8"))?;
    let lower = text.to_ascii_lowercase();
    if !lower.contains("<svg") || !lower.contains("</svg>") {
        return Err(PackageBuildError::InvalidResource("invalid SVG root"));
    }
    for forbidden in [
        "<script",
        "javascript:",
        "<foreignobject",
        "onload=",
        "onclick=",
        "onerror=",
        "http://",
        "https://",
    ] {
        // Allow standard xmlns="http://www.w3.org/2000/svg"
        if forbidden == "http://" {
            let cleaned = lower.replace("http://www.w3.org/2000/svg", "");
            if cleaned.contains("http://") {
                return Err(PackageBuildError::InvalidResource(
                    "external HTTP URLs forbidden in SVG",
                ));
            }
        } else if lower.contains(forbidden) {
            return Err(PackageBuildError::InvalidResource(
                "active or external content forbidden in SVG",
            ));
        }
    }
    Ok(())
}

fn prepare_format3_assets(
    project: &Project,
    resources: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<(String, Vec<u8>)>, PackageBuildError> {
    if project.resources.len() > MAX_FORMAT3_ASSETS {
        return Err(PackageBuildError::InvalidResource(
            "too many embedded resources for format-3 package",
        ));
    }
    let mut out = Vec::with_capacity(project.resources.len());
    for res in &project.resources {
        let id = res.id.as_str();
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
            || id.contains("..")
        {
            return Err(PackageBuildError::InvalidResource("unsafe resource id"));
        }
        let bytes = resources
            .get(id)
            .or_else(|| resources.get(&res.path))
            .ok_or(PackageBuildError::InvalidResource("missing resource bytes"))?;
        let expected_sha = res
            .sha256
            .as_deref()
            .ok_or(PackageBuildError::InvalidResource(
                "missing resource sha256",
            ))?;
        if sha256_hex(bytes) != expected_sha {
            return Err(PackageBuildError::InvalidResource(
                "resource SHA-256 mismatch",
            ));
        }
        let media = res.media_type.as_deref().unwrap_or("");
        match (&res.kind, media) {
            (ResourceKind::Image, "image/png" | "image/jpeg") => {
                decode_bounded_raster_checked(media, bytes, None, &RasterLimits::DEFAULT).map_err(
                    |_| PackageBuildError::InvalidResource("B5-07 raster decode failed"),
                )?;
            }
            (ResourceKind::Vector, "image/svg+xml") => {
                validate_safe_svg(bytes)?;
            }
            _ => {
                return Err(PackageBuildError::InvalidResource(
                    "unsupported resource kind or MIME type",
                ));
            }
        }
        out.push((format!("assets/{id}"), bytes.clone()));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Build a deterministic **format-3** signed `.hmipkg` containing a validated
/// frozen canonical schema-v2 `project.json` payload (REUSE-04 P2).
///
/// Format 3 reuses format-2's archive limits, manifest integrity hashes,
/// `packageId` identity formula, and Ed25519 signature over the exact
/// finalized `manifest.json` bytes, while carrying canonical schema-v2 JSON
/// (`schemaVersion = 2`, `format = "hmi-studio.project"`) in `project.json`.
pub fn build_canonical_signed_package(
    project: &Project,
    settings: RuntimeSettings,
    meta: SignedPackageMeta,
    signer: &dyn ManifestSigner,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    build_canonical_signed_package_with_resources(
        project,
        &BTreeMap::new(),
        settings,
        meta,
        signer,
        compression,
        false,
    )
}

/// Build a signed format-3 package with explicit consent for isolated quarantine simulation.
pub fn build_canonical_signed_package_with_quarantine_opt_in(
    project: &Project,
    settings: RuntimeSettings,
    meta: SignedPackageMeta,
    signer: &dyn ManifestSigner,
    compression: Compression,
    allow_quarantined_simulation: bool,
) -> Result<BuiltPackage, PackageBuildError> {
    build_canonical_signed_package_with_resources(
        project,
        &BTreeMap::new(),
        settings,
        meta,
        signer,
        compression,
        allow_quarantined_simulation,
    )
}

/// Build a signed format-3 package with optional B5-07-verified embedded assets
/// and support for both `SIMULATED` and `LIVE` modes (REUSE-04 P2 Phase 3).
pub fn build_canonical_signed_package_with_resources(
    project: &Project,
    resources: &BTreeMap<String, Vec<u8>>,
    settings: RuntimeSettings,
    meta: SignedPackageMeta,
    signer: &dyn ManifestSigner,
    compression: Compression,
    allow_quarantined_simulation: bool,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_common_meta(&meta.version, meta.created_at_ms, &meta.created_by)?;
    if meta.sequence <= 0 {
        return Err(PackageBuildError::InvalidMetadata(
            "format-3 signed sequence must be > 0",
        ));
    }
    let key_id = signer.key_id();
    if key_id.trim().is_empty() {
        return Err(PackageBuildError::Signing(SigningError::InvalidKeyId));
    }
    let compile_mode = match settings.values {
        RuntimeValues::Simulated => CompileMode::DevelopmentSimulation,
        RuntimeValues::Live => CompileMode::ProductionLive,
    };
    if !quarantine_allows(project, compile_mode, allow_quarantined_simulation) {
        return Err(PackageBuildError::QuarantinedProjectRefused);
    }
    if settings.values == RuntimeValues::Live && !has_valid_canonical_live_mapping(project) {
        return Err(PackageBuildError::LiveMappingRequired);
    }
    validate_canonical_write_policies(project)?;

    let verified_assets = prepare_format3_assets(project, resources)?;

    let project_str = save_project(project).map_err(|_| PackageBuildError::InvalidProjectJson)?;
    let project_json = project_str.as_bytes();
    if project_json.is_empty() || project_json.len() > MAX_INPUT_BYTES {
        return Err(PackageBuildError::SizeLimit);
    }

    let runtime_json = format_json_4space(&settings)?;
    let project_sha = sha256_hex(project_json);
    let runtime_sha = sha256_hex(&runtime_json);
    let project_size =
        u32::try_from(project_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;
    let runtime_size =
        u32::try_from(runtime_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;

    let mut files = vec![
        ManifestFile {
            path: PROJECT_ENTRY.to_owned(),
            sha256: project_sha,
            size_bytes: project_size,
        },
        ManifestFile {
            path: RUNTIME_ENTRY.to_owned(),
            sha256: runtime_sha,
            size_bytes: runtime_size,
        },
    ];
    for (asset_path, asset_bytes) in &verified_assets {
        let size_bytes =
            u32::try_from(asset_bytes.len()).map_err(|_| PackageBuildError::SizeLimit)?;
        files.push(ManifestFile {
            path: asset_path.clone(),
            sha256: sha256_hex(asset_bytes),
            size_bytes,
        });
    }

    let mut manifest = PackageManifest {
        format: 3,
        package_id: String::new(),
        project_name: project.metadata.name.clone(),
        version: meta.version.trim().to_owned(),
        schema_version: CURRENT_SCHEMA_VERSION,
        created_at_ms: meta.created_at_ms,
        created_by: meta.created_by,
        startup_screen: Some(project.navigation.start_screen.as_str().to_owned()),
        files,
        sequence: Some(meta.sequence),
        publisher_key_id: Some(key_id.to_owned()),
    };

    let canonical_blank = format_json_4space(&manifest)?;
    let package_id = sha256_hex(&canonical_blank);
    manifest.package_id = package_id.clone();
    let manifest_json = format_json_4space(&manifest)?;

    let signature = signer.sign_manifest(&manifest_json)?;
    if signature.key_id != key_id {
        return Err(PackageBuildError::Signing(SigningError::KeyIdMismatch));
    }
    let signature_json = format_json_4space(&signature)?;

    let mut zip_entries: Vec<(&str, &[u8])> = Vec::with_capacity(4 + verified_assets.len());
    zip_entries.push((MANIFEST_ENTRY, &manifest_json));
    zip_entries.push((PROJECT_ENTRY, project_json));
    zip_entries.push((RUNTIME_ENTRY, &runtime_json));
    for (asset_path, asset_bytes) in &verified_assets {
        zip_entries.push((asset_path.as_str(), asset_bytes.as_slice()));
    }
    zip_entries.push((SIGNATURE_ENTRY, &signature_json));

    let archive_bytes = write_deterministic_zip(&zip_entries, compression)?;
    let decoded = decode_runtime_package_for_verification(&archive_bytes)
        .map_err(|e| PackageBuildError::SelfVerificationFailed(format!("{e:?}")))?;
    if decoded.package_id() != package_id
        || decoded.signed_entries() != Some((manifest_json.as_slice(), signature_json.as_slice()))
    {
        return Err(PackageBuildError::SelfVerificationFailed(
            "format-3 transport identity or signed entries differ".into(),
        ));
    }

    Ok(BuiltPackage {
        format: PackageFormat::Format3Canonical,
        package_id,
        archive_sha256: sha256_hex(&archive_bytes),
        manifest_json,
        runtime_json,
        signature_json: Some(signature_json),
        archive_bytes,
    })
}

/// Build a deterministic **format-3** unsigned `.hmipkg` for isolated local
/// development/simulation (`Delivery::FILE` when `allowUntrustedFiles=true`).
pub fn build_canonical_unsigned_package(
    project: &Project,
    settings: RuntimeSettings,
    meta: UnsignedPackageMeta,
    compression: Compression,
) -> Result<BuiltPackage, PackageBuildError> {
    build_canonical_unsigned_package_with_quarantine_opt_in(
        project,
        settings,
        meta,
        compression,
        false,
    )
}

/// Build an unsigned format-3 package with explicit consent for isolated quarantine simulation.
pub fn build_canonical_unsigned_package_with_quarantine_opt_in(
    project: &Project,
    settings: RuntimeSettings,
    meta: UnsignedPackageMeta,
    compression: Compression,
    allow_quarantined_simulation: bool,
) -> Result<BuiltPackage, PackageBuildError> {
    validate_common_meta(&meta.version, meta.created_at_ms, &meta.created_by)?;
    let compile_mode = match settings.values {
        RuntimeValues::Simulated => CompileMode::DevelopmentSimulation,
        RuntimeValues::Live => CompileMode::ProductionLive,
    };
    if !quarantine_allows(project, compile_mode, allow_quarantined_simulation) {
        return Err(PackageBuildError::QuarantinedProjectRefused);
    }
    if settings.values == RuntimeValues::Live {
        return Err(PackageBuildError::LiveMappingRequired);
    }
    let project_str = save_project(project).map_err(|_| PackageBuildError::InvalidProjectJson)?;
    let project_json = project_str.as_bytes();
    if project_json.is_empty() || project_json.len() > MAX_INPUT_BYTES {
        return Err(PackageBuildError::SizeLimit);
    }

    let runtime_json = format_json_4space(&settings)?;
    let project_sha = sha256_hex(project_json);
    let runtime_sha = sha256_hex(&runtime_json);
    let project_size =
        u32::try_from(project_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;
    let runtime_size =
        u32::try_from(runtime_json.len()).map_err(|_| PackageBuildError::SizeLimit)?;

    let mut manifest = PackageManifest {
        format: 3,
        package_id: String::new(),
        project_name: project.metadata.name.clone(),
        version: meta.version.trim().to_owned(),
        schema_version: CURRENT_SCHEMA_VERSION,
        created_at_ms: meta.created_at_ms,
        created_by: meta.created_by,
        startup_screen: Some(project.navigation.start_screen.as_str().to_owned()),
        files: vec![
            ManifestFile {
                path: PROJECT_ENTRY.to_owned(),
                sha256: project_sha,
                size_bytes: project_size,
            },
            ManifestFile {
                path: RUNTIME_ENTRY.to_owned(),
                sha256: runtime_sha,
                size_bytes: runtime_size,
            },
        ],
        sequence: None,
        publisher_key_id: None,
    };

    let canonical_blank = format_json_4space(&manifest)?;
    let package_id = sha256_hex(&canonical_blank);
    manifest.package_id = package_id.clone();
    let manifest_json = format_json_4space(&manifest)?;

    let archive_bytes = write_deterministic_zip(
        &[
            (MANIFEST_ENTRY, &manifest_json),
            (PROJECT_ENTRY, project_json),
            (RUNTIME_ENTRY, &runtime_json),
        ],
        compression,
    )?;

    Ok(BuiltPackage {
        format: PackageFormat::Format3Canonical,
        package_id,
        archive_sha256: sha256_hex(&archive_bytes),
        manifest_json,
        runtime_json,
        signature_json: None,
        archive_bytes,
    })
}

#[cfg(test)]
#[path = "package_golden_tests.rs"]
mod golden_tests;

#[cfg(test)]
#[path = "signing_o8_tests.rs"]
mod signing_o8_tests;
