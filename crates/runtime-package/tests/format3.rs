use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use hmi_project_model::id::{NodeId, ProjectId, ScreenId};
use hmi_project_model::model::{
    Arrangement, ComponentKind, CrossAlignment, Element, Insets, LocalizedText, Node, Project,
    Screen, ScreenKind, Size,
};
use hmi_project_model::{load_project, CURRENT_SCHEMA_VERSION, FORMAT_ID};
use hmi_runtime_package::signing::verify_manifest_signature;
use hmi_runtime_package::{
    build_canonical_signed_package, build_canonical_unsigned_package, Compression,
    Ed25519TestSigner, PackageBuildError, PackageFormat, PackageManifest, PackageSignature,
    RuntimeSettings, RuntimeValues, SignedPackageMeta, UnsignedPackageMeta,
};
use serde_json::json;
use zip::ZipArchive;

const TV1_SEED: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

fn synthetic_nested_project() -> Project {
    let mut title = Node::new(
        NodeId::new("n-title").expect("valid node id"),
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    title
        .properties
        .insert("text".into(), json!("Line 1 Control"));

    let mut status = Node::new(
        NodeId::new("n-status").expect("valid node id"),
        Element::Component {
            kind: ComponentKind::Indicator,
        },
    );
    status.properties.insert("active".into(), json!(true));

    let mut toolbar = Node::new(
        NodeId::new("n-toolbar").expect("valid node id"),
        Element::Row {
            arrangement: Arrangement::SpaceBetween,
            alignment: CrossAlignment::Center,
            spacing: 8.0,
            wrap: false,
        },
    );
    toolbar.layout.padding = Insets::all(8.0);
    toolbar.children.push(status);

    let mut root = Node::new(
        NodeId::new("n-root").expect("valid node id"),
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 12.0,
            wrap: false,
        },
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);
    root.children.push(title);
    root.children.push(toolbar);

    let screen = Screen {
        id: ScreenId::new("scr-overview").expect("valid screen id"),
        name: "Overview".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Line 1 Overview".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    Project::new(
        ProjectId::new("prj-p2-nested").expect("valid project id"),
        "Nested Layout P2",
        screen,
    )
}

#[test]
fn format3_signed_package_is_deterministic_valid_schema_v2_and_verifies_ed25519() {
    let project = synthetic_nested_project();
    let base = Ed25519TestSigner::from_seed("tmp", TV1_SEED).expect("signer from seed");
    let key_id = base.public_key_sha256();
    let signer = Ed25519TestSigner::from_seed(&key_id, TV1_SEED).expect("signer with key id");
    let meta = SignedPackageMeta {
        version: "3.0.0".into(),
        created_at_ms: 1_700_000_003_000,
        created_by: "reuse-04-p2-test".into(),
        sequence: 1,
    };

    let built_a = build_canonical_signed_package(
        &project,
        RuntimeSettings::default(),
        meta.clone(),
        &signer,
        Compression::Deflated,
    )
    .expect("build format-3 package A");
    let built_b = build_canonical_signed_package(
        &project,
        RuntimeSettings::default(),
        meta,
        &signer,
        Compression::Deflated,
    )
    .expect("build format-3 package B");

    assert_eq!(built_a.format(), PackageFormat::Format3Canonical);
    assert_eq!(built_a.archive_bytes(), built_b.archive_bytes());
    assert_eq!(built_a.package_id(), built_b.package_id());
    assert_eq!(built_a.archive_sha256(), built_b.archive_sha256());
    let verified = hmi_runtime_package::package::verify_signed_package_archive(
        built_a.archive_bytes(),
        &signer.public_key_bytes(),
        &key_id,
    )
    .expect("format-3 archive verifier");
    assert_eq!(verified.package_id, built_a.package_id());
    assert!(hmi_legacy_import::package::decode_runtime_package(built_a.archive_bytes()).is_err());

    let mut zip = ZipArchive::new(Cursor::new(built_a.archive_bytes())).expect("open zip");
    let names: Vec<String> = (0..zip.len())
        .map(|i| {
            zip.by_index(i)
                .expect("zip entry")
                .name()
                .expect("utf8 entry name")
                .into_owned()
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "manifest.json",
            "project.json",
            "runtime.json",
            "signature.json"
        ]
    );

    let mut manifest_bytes = Vec::new();
    zip.by_name("manifest.json")
        .expect("manifest entry")
        .read_to_end(&mut manifest_bytes)
        .expect("read manifest");
    let manifest: PackageManifest =
        serde_json::from_slice(&manifest_bytes).expect("parse manifest");
    assert_eq!(manifest.format, 3);
    assert_eq!(manifest.schema_version, CURRENT_SCHEMA_VERSION);
    assert_eq!(manifest.package_id, built_a.package_id());
    assert_eq!(manifest.startup_screen.as_deref(), Some("scr-overview"));

    let mut sig_bytes = Vec::new();
    zip.by_name("signature.json")
        .expect("signature entry")
        .read_to_end(&mut sig_bytes)
        .expect("read signature");
    let signature: PackageSignature = serde_json::from_slice(&sig_bytes).expect("parse signature");
    verify_manifest_signature(
        &signer.public_key_bytes(),
        &key_id,
        &manifest_bytes,
        &signature,
    )
    .expect("verify signature");

    let mut project_str = String::new();
    zip.by_name("project.json")
        .expect("project entry")
        .read_to_string(&mut project_str)
        .expect("read project");
    let parsed_val: serde_json::Value =
        serde_json::from_str(&project_str).expect("parse project json");
    assert_eq!(parsed_val["format"], FORMAT_ID);
    assert_eq!(parsed_val["schemaVersion"], CURRENT_SCHEMA_VERSION);
    let reloaded = load_project(&project_str).expect("load schema v2").project;
    assert_eq!(reloaded, project);
}

#[test]
fn format3_unsigned_works_for_simulation_and_live_is_refused_in_first_slice() {
    let project = synthetic_nested_project();
    let unsigned = build_canonical_unsigned_package(
        &project,
        RuntimeSettings::default(),
        UnsignedPackageMeta {
            version: "3.0.0".into(),
            created_at_ms: 1_700_000_003_000,
            created_by: "reuse-04-p2-test".into(),
        },
        Compression::Deflated,
    )
    .expect("build unsigned format-3");
    assert_eq!(unsigned.format(), PackageFormat::Format3Canonical);
    assert!(unsigned.signature_json().is_none());

    let live_settings = RuntimeSettings {
        values: RuntimeValues::Live,
        ..RuntimeSettings::default()
    };
    let err = build_canonical_unsigned_package(
        &project,
        live_settings,
        UnsignedPackageMeta {
            version: "3.0.0".into(),
            created_at_ms: 1_700_000_003_000,
            created_by: "reuse-04-p2-test".into(),
        },
        Compression::Deflated,
    )
    .expect_err("live mode refused in first slice");
    assert_eq!(err, PackageBuildError::LiveMappingRequired);
}

#[test]
fn format3_quarantine_requires_explicit_simulation_consent_for_both_writers() {
    use hmi_runtime_package::package::{
        build_canonical_signed_package_with_quarantine_opt_in,
        build_canonical_unsigned_package_with_quarantine_opt_in,
    };

    let mut project = synthetic_nested_project();
    project.id = ProjectId::new("legacy-project-nested").expect("valid import id");
    let signer = Ed25519TestSigner::from_seed("test", TV1_SEED).expect("test signer");
    let signed = SignedPackageMeta {
        version: "3".into(),
        created_at_ms: 1,
        created_by: "test".into(),
        sequence: 1,
    };
    let unsigned = UnsignedPackageMeta {
        version: signed.version.clone(),
        created_at_ms: signed.created_at_ms,
        created_by: signed.created_by.clone(),
    };
    let compression = Compression::Deflated;
    let simulation = RuntimeSettings::default();
    assert_eq!(
        build_canonical_signed_package(&project, simulation, signed.clone(), &signer, compression)
            .expect_err("quarantined signing requires consent"),
        PackageBuildError::QuarantinedProjectRefused
    );
    assert_eq!(
        build_canonical_unsigned_package(&project, simulation, unsigned.clone(), compression)
            .expect_err("quarantined export requires consent"),
        PackageBuildError::QuarantinedProjectRefused
    );
    for settings in [
        simulation,
        RuntimeSettings {
            values: RuntimeValues::Live,
            ..simulation
        },
    ] {
        let signed_result = build_canonical_signed_package_with_quarantine_opt_in(
            &project,
            settings,
            signed.clone(),
            &signer,
            compression,
            true,
        );
        let unsigned_result = build_canonical_unsigned_package_with_quarantine_opt_in(
            &project,
            settings,
            unsigned.clone(),
            compression,
            true,
        );
        for result in [signed_result, unsigned_result] {
            if settings.values == RuntimeValues::Simulated {
                result.expect("explicitly authorized simulation");
            } else {
                assert_eq!(
                    result.expect_err("LIVE refused for quarantined project"),
                    PackageBuildError::QuarantinedProjectRefused
                );
            }
        }
    }
}

#[test]
fn format3_live_with_b5_07_assets_and_write_policy_fail_closed() {
    use hmi_project_model::id::{ConnectionId, ResourceId, TagId};
    use hmi_project_model::model::v2::{
        CommandKind, ConnectionPolicy, DriverKindV2, TagWritePolicy, WriteLimits,
    };
    use hmi_project_model::model::{
        Connection, DataType, DriverKind, Resource, ResourceKind, Tag, TagAccess,
    };
    use hmi_runtime_package::build_canonical_signed_package_with_resources;
    use sha2::{Digest, Sha256};

    // 1x1 valid PNG
    let png: Vec<u8> = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8,
        0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    let png_sha = format!("{:x}", Sha256::digest(&png));

    let conn_id = ConnectionId::new("conn-sim").expect("valid conn id");
    let tag_id = TagId::new("tag-start").expect("valid tag id");

    let mut project = synthetic_nested_project();
    project.connections.push(Connection {
        id: conn_id.clone(),
        name: "Sim".into(),
        driver: DriverKind::Simulator,
        endpoint: None,
        parameters: BTreeMap::new(),
        credential_ref: None,
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: tag_id.clone(),
        name: "Start".into(),
        data_type: DataType::Bool,
        connection: Some(conn_id.clone()),
        address: Some("sim.start".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(false)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.connections.push(ConnectionPolicy {
        connection: conn_id,
        driver: DriverKindV2::Loopback,
        commissioning_allowed: false,
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tag_id,
        command: CommandKind::Momentary,
        confirmation_required: false,
        critical: false,
        write_confirmed: true,
        pulse_ms: Some(250),
        limits: WriteLimits::default(),
    });
    project.resources.push(Resource {
        id: ResourceId::new("res-logo").expect("valid resource id"),
        kind: ResourceKind::Image,
        path: "assets/res-logo.png".into(),
        media_type: Some("image/png".into()),
        sha256: Some(png_sha),
        extensions: BTreeMap::new(),
    });

    let mut assets = BTreeMap::new();
    assets.insert("res-logo".to_owned(), png);

    let signer = Ed25519TestSigner::from_seed("hmiforge-test-pub-1", TV1_SEED).expect("signer");
    let meta = SignedPackageMeta {
        version: "1.0.0".into(),
        created_at_ms: 1_777_000_000_000,
        created_by: "test".into(),
        sequence: 1,
    };
    let live_settings = RuntimeSettings {
        values: RuntimeValues::Live,
        ..RuntimeSettings::default()
    };

    // Valid LIVE + B5-07 asset succeeds
    let built = build_canonical_signed_package_with_resources(
        &project,
        &assets,
        live_settings,
        meta.clone(),
        &signer,
        Compression::Stored,
        false,
    )
    .expect("valid LIVE format-3 package with verified asset");
    assert!(!built.package_id().is_empty());
    let verified = hmi_runtime_package::package::verify_signed_package_archive(
        built.archive_bytes(),
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1",
    )
    .expect("format-3 archive with asset verifies");
    assert_eq!(verified.package_id, built.package_id());
    assert!(hmi_legacy_import::package::decode_runtime_package(built.archive_bytes()).is_err());

    // Tampered asset bytes fail closed on SHA-256 check
    let mut bad_assets = BTreeMap::new();
    bad_assets.insert("res-logo".to_owned(), vec![1, 2, 3, 4]);
    let err = build_canonical_signed_package_with_resources(
        &project,
        &bad_assets,
        live_settings,
        meta.clone(),
        &signer,
        Compression::Stored,
        false,
    )
    .expect_err("tampered asset must fail closed");
    assert!(matches!(err, PackageBuildError::InvalidResource(_)));

    // F01 out-of-range momentary pulse_ms fails closed
    let mut bad_policy = project.clone();
    bad_policy.v2.industrial.tags[0].pulse_ms = Some(99);
    let err = build_canonical_signed_package_with_resources(
        &bad_policy,
        &assets,
        live_settings,
        meta,
        &signer,
        Compression::Stored,
        false,
    )
    .expect_err("F01 pulse_ms < 100 must fail closed");
    assert!(matches!(err, PackageBuildError::InvalidWritePolicy(_)));
}

#[test]
fn format3_verifier_refuses_missing_extra_duplicate_and_tampered_assets() {
    use hmi_project_model::id::{ConnectionId, ResourceId, TagId};
    use hmi_project_model::model::v2::{
        CommandKind, ConnectionPolicy, DriverKindV2, TagWritePolicy, WriteLimits,
    };
    use hmi_project_model::model::{
        Connection, DataType, DriverKind, Resource, ResourceKind, Tag, TagAccess,
    };
    use hmi_runtime_package::build_canonical_signed_package_with_resources;
    use hmi_runtime_package::package::verify_signed_package_archive;
    use sha2::{Digest, Sha256};
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    let png: Vec<u8> = vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0xF8,
        0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D, 0xB0, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    let png_sha = format!("{:x}", Sha256::digest(&png));
    let conn_id = ConnectionId::new("conn-sim").expect("conn");
    let tag_id = TagId::new("tag-start").expect("tag");

    let mut project = synthetic_nested_project();
    project.connections.push(Connection {
        id: conn_id.clone(),
        name: "Sim".into(),
        driver: DriverKind::Simulator,
        endpoint: None,
        parameters: BTreeMap::new(),
        credential_ref: None,
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: tag_id.clone(),
        name: "Start".into(),
        data_type: DataType::Bool,
        connection: Some(conn_id.clone()),
        address: Some("sim.start".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(false)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.connections.push(ConnectionPolicy {
        connection: conn_id,
        driver: DriverKindV2::Loopback,
        commissioning_allowed: false,
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tag_id,
        command: CommandKind::Momentary,
        confirmation_required: false,
        critical: false,
        write_confirmed: true,
        pulse_ms: Some(250),
        limits: WriteLimits::default(),
    });
    project.resources.push(Resource {
        id: ResourceId::new("res-logo").expect("res"),
        kind: ResourceKind::Image,
        path: "assets/res-logo.png".into(),
        media_type: Some("image/png".into()),
        sha256: Some(png_sha),
        extensions: BTreeMap::new(),
    });
    let assets = BTreeMap::from([("res-logo".to_owned(), png.clone())]);
    let signer = Ed25519TestSigner::from_seed("hmiforge-test-pub-1", TV1_SEED).expect("signer");
    let built = build_canonical_signed_package_with_resources(
        &project,
        &assets,
        RuntimeSettings {
            values: RuntimeValues::Live,
            ..RuntimeSettings::default()
        },
        SignedPackageMeta {
            version: "1.0.0".into(),
            created_at_ms: 1_777_000_000_000,
            created_by: "test".into(),
            sequence: 1,
        },
        &signer,
        Compression::Stored,
        false,
    )
    .expect("valid signed format-3 package");

    // Extract original entries in order
    let mut orig_entries: Vec<(String, Vec<u8>)> = Vec::new();
    {
        let mut zip = ZipArchive::new(Cursor::new(built.archive_bytes())).expect("open zip");
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).expect("entry");
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).expect("read");
            orig_entries.push((f.name().expect("name").into_owned(), buf));
        }
    }
    let repack = |entries: &[(String, Vec<u8>)]| -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut out);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            for (name, data) in entries {
                w.start_file(name, opts).expect("start");
                w.write_all(data).expect("write");
            }
            w.finish().expect("finish");
        }
        out.into_inner()
    };

    // 1. Missing manifest-listed asset
    let missing: Vec<_> = orig_entries
        .iter()
        .filter(|(n, _)| n != "assets/res-logo")
        .cloned()
        .collect();
    assert!(verify_signed_package_archive(
        &repack(&missing),
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1"
    )
    .is_err());

    // 2. Extra unmanifested asset
    let mut extra = orig_entries.clone();
    extra.push(("assets/unlisted".into(), png.clone()));
    assert!(verify_signed_package_archive(
        &repack(&extra),
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1"
    )
    .is_err());

    // 3. Duplicate asset entry in ZIP (repack with same-length placeholder then patch filename bytes)
    let mut dup_entries = orig_entries.clone();
    dup_entries.push(("assets/res-log2".into(), png));
    let mut dup_zip = repack(&dup_entries);
    for w in dup_zip
        .windows(15)
        .enumerate()
        .filter_map(|(i, b)| {
            if b == b"assets/res-log2" {
                Some(i)
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
    {
        dup_zip[w..w + 15].copy_from_slice(b"assets/res-logo");
    }
    assert!(verify_signed_package_archive(
        &dup_zip,
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1"
    )
    .is_err());

    // 4. Tampered asset bytes
    let mut tampered = orig_entries.clone();
    for (name, data) in &mut tampered {
        if name == "assets/res-logo" {
            data[0] ^= 0xFF;
        }
    }
    assert!(verify_signed_package_archive(
        &repack(&tampered),
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1"
    )
    .is_err());

    // 5. Tampered signature bytes
    let mut bad_sig = orig_entries;
    for (name, data) in &mut bad_sig {
        if name == "signature.json" {
            let s = String::from_utf8(data.clone()).expect("utf8");
            *data = s.replace("Ed25519", "Ed25518").into_bytes();
        }
    }
    assert!(verify_signed_package_archive(
        &repack(&bad_sig),
        &signer.public_key_bytes(),
        "hmiforge-test-pub-1"
    )
    .is_err());
}
