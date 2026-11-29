//! Emits deterministic synthetic format-1 and format-2 `.hmipkg` packages
//! compiled through the actual `hmi-runtime-package` compiler and public
//! package writers for cross-runtime interoperability validation.
//!
//! Usage:
//!   cargo run --locked --example emit_interop_fixtures -- <output-dir>

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use hmi_project_model::id::{
    ComponentDefinitionId, ConnectionId, EnumerationId, NodeId, PermissionId, ProjectId,
    ResourceId, RoleId, ScreenId, TagId, ThemeId, UnitId,
};
use hmi_project_model::load_project;
use hmi_project_model::model::v2::{
    CommandKind, ConnectionPolicy, DriverKindV2, Permission, Role, SecurityPolicy, TagWritePolicy,
    WriteLimits,
};
use hmi_project_model::model::v2_bindings::{EnumerationDefinition, EnumerationEntry};
use hmi_project_model::model::{
    Action, Alignment, Arrangement, BindingMode, BindingSource, ComponentDefinition, ComponentKind,
    Connection, CrossAlignment, DataType, DriverKind, Element, EngineeringUnit, EventHandler,
    EventKind, GridCell, Insets, LocalizedText, Node, Position, Project, PropertyBinding, Resource,
    ResourceKind, Screen, ScreenKind, ScrollDirection, Size, Tag, TagAccess, TagRef, Theme, Track,
    Visibility,
};
use hmi_runtime_package::{
    build_canonical_signed_package, build_canonical_signed_package_with_resources,
    build_canonical_unsigned_package, build_signed_package, build_unsigned_package,
    compile_project, BuiltPackage, CompileMode, CompileOptions, Compression, Ed25519TestSigner,
    RuntimeSettings, RuntimeValues, SignedPackageMeta, UnsignedPackageMeta,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

// Official RFC 8032 Section 7.1 Test Vector 1 & 2 seeds (public test constants only).
const TV1_SEED: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];
const TV2_SEED: [u8; 32] = [
    0x4c, 0xcd, 0x08, 0x9b, 0x28, 0xff, 0x96, 0xda, 0x9d, 0xb6, 0xc3, 0x46, 0xec, 0x11, 0x4e, 0x0f,
    0x5b, 0x8a, 0x31, 0x9f, 0x35, 0xab, 0xa6, 0x24, 0xda, 0x8c, 0xf6, 0xed, 0x4f, 0xb8, 0xa6, 0xfb,
];

// Valid 1x1 red RGBA PNG (70 bytes).
const VALID_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

// Valid 2x3 baseline JPEG.
const VALID_JPEG_B64: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAMCAgICAgMCAgIDAwMDBAYEBAQEBAgGBgUGCQgKCgkICQkKDA8MCgsOCwkJDRENDg8QEBEQCgwSExIQEw8QEBD/wAALCAADAAIBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACf/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AVN//2Q==";

const VALID_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect x="0" y="0" width="8" height="8" fill="#00aa55"/></svg>"##;

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn build_industrial_live_v10() -> Result<(Project, BTreeMap<String, Vec<u8>>), String> {
    let mut root = Node::new(
        NodeId::new("n-root").map_err(|e| e.to_string())?,
        Element::Absolute {},
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);

    let mut lbl = Node::new(
        NodeId::new("n-lbl").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    lbl.layout.position = Some(Position { x: 16.0, y: 24.0 });
    lbl.layout.width = Size::fixed(200.0);
    lbl.layout.height = Size::fixed(36.0);
    lbl.properties.insert("text".into(), json!("Boiler Ready"));
    root.children.push(lbl);

    let screen = Screen {
        id: ScreenId::new("scr-main").map_err(|e| e.to_string())?,
        name: "Main".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Main Screen".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    let mut project = Project::new(
        ProjectId::new("prj-boiler").map_err(|e| e.to_string())?,
        "Boiler HMI",
        screen,
    );

    project.units.push(EngineeringUnit {
        id: UnitId::new("u-bar").map_err(|e| e.to_string())?,
        symbol: "bar".into(),
        name: Some(LocalizedText::Literal("Bar".into())),
        quantity: Some("pressure".into()),
    });
    project.connections.push(Connection {
        id: ConnectionId::new("conn-plc").map_err(|e| e.to_string())?,
        name: "Line 1 S7".into(),
        driver: DriverKind::SiemensS7,
        endpoint: Some("10.0.0.10:102".into()),
        parameters: BTreeMap::from([("rack".into(), json!(0)), ("slot".into(), json!(1))]),
        credential_ref: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.connections.push(ConnectionPolicy {
        connection: ConnectionId::new("conn-plc").map_err(|e| e.to_string())?,
        driver: DriverKindV2::SiemensS7,
        commissioning_allowed: false,
    });
    project.tags.push(Tag {
        id: TagId::new("tag-pressure").map_err(|e| e.to_string())?,
        name: "Boiler/Pressure".into(),
        data_type: DataType::Float32,
        connection: Some(ConnectionId::new("conn-plc").map_err(|e| e.to_string())?),
        address: Some("DB10.REAL0".into()),
        access: TagAccess::Read,
        unit: Some(UnitId::new("u-bar").map_err(|e| e.to_string())?),
        range: None,
        initial_value: Some(json!(1.5)),
        scan_rate_ms: 250,
        description: Some("Steam pressure".into()),
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: TagId::new("tag-setpoint").map_err(|e| e.to_string())?,
        name: "Boiler/Setpoint".into(),
        data_type: DataType::Int32,
        connection: Some(ConnectionId::new("conn-plc").map_err(|e| e.to_string())?),
        address: Some("DB10.DINT4".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(50)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: TagId::new("tag-setpoint").map_err(|e| e.to_string())?,
        command: CommandKind::Setpoint,
        confirmation_required: true,
        critical: false,
        write_confirmed: true,
        pulse_ms: None,
        limits: WriteLimits {
            min: Some(serde_json::Number::from(0)),
            max: Some(serde_json::Number::from(100)),
            step: Some(serde_json::Number::from(5)),
        },
    });
    project.v2.industrial.security = SecurityPolicy {
        permissions: vec![Permission {
            id: PermissionId::new("perm-operate").map_err(|e| e.to_string())?,
            name: "Operate".into(),
        }],
        roles: vec![Role {
            id: RoleId::new("role-op").map_err(|e| e.to_string())?,
            name: "Operator".into(),
            permissions: vec![PermissionId::new("perm-operate").map_err(|e| e.to_string())?],
        }],
        anonymous_role: None,
        auto_logout_seconds: Some(300),
    };
    project
        .v2
        .bindings
        .enumerations
        .push(EnumerationDefinition {
            id: EnumerationId::new("enum-mode").map_err(|e| e.to_string())?,
            name: "Mode".into(),
            data_type: DataType::Int32,
            entries: vec![
                EnumerationEntry {
                    value: json!(0),
                    label: LocalizedText::Literal("Off".into()),
                    color: Some("#888888".into()),
                },
                EnumerationEntry {
                    value: json!(1),
                    label: LocalizedText::Literal("Auto".into()),
                    color: Some("#00aa00".into()),
                },
            ],
        });

    let valid_jpeg = STANDARD
        .decode(VALID_JPEG_B64)
        .map_err(|e| format!("jpeg b64: {e}"))?;
    let png_sha = sha256_hex(VALID_PNG);
    let jpg_sha = sha256_hex(&valid_jpeg);
    let svg_sha = sha256_hex(VALID_SVG);
    let png_path = format!("assets/{png_sha}.png");
    let jpg_path = format!("assets/{jpg_sha}.jpg");
    let svg_path = format!("assets/{svg_sha}.svg");
    project.resources.push(Resource {
        id: ResourceId::new("res-png").map_err(|e| e.to_string())?,
        kind: ResourceKind::Image,
        path: png_path.clone(),
        media_type: Some("image/png".into()),
        sha256: Some(png_sha),
        extensions: BTreeMap::new(),
    });
    project.resources.push(Resource {
        id: ResourceId::new("res-jpg").map_err(|e| e.to_string())?,
        kind: ResourceKind::Image,
        path: jpg_path.clone(),
        media_type: Some("image/jpeg".into()),
        sha256: Some(jpg_sha),
        extensions: BTreeMap::new(),
    });
    project.resources.push(Resource {
        id: ResourceId::new("res-svg").map_err(|e| e.to_string())?,
        kind: ResourceKind::Vector,
        path: svg_path.clone(),
        media_type: Some("image/svg+xml".into()),
        sha256: Some(svg_sha),
        extensions: BTreeMap::new(),
    });
    let resources = BTreeMap::from([
        (png_path, VALID_PNG.to_vec()),
        (jpg_path, valid_jpeg),
        (svg_path, VALID_SVG.to_vec()),
    ]);
    Ok((project, resources))
}

fn write_pkg(out_dir: &Path, name: &str, pkg: &BuiltPackage) -> Result<Value, String> {
    let path = out_dir.join(name);
    fs::write(&path, pkg.archive_bytes()).map_err(|e| format!("write {name}: {e}"))?;
    Ok(json!({
        "file": name,
        "format": match pkg.format() {
            hmi_runtime_package::PackageFormat::Format1Unsigned => 1,
            hmi_runtime_package::PackageFormat::Format2Signed => 2,
            hmi_runtime_package::PackageFormat::Format3Canonical => 3,
        },
        "packageId": pkg.package_id(),
        "archiveSha256": pkg.archive_sha256(),
        "archiveBytes": pkg.archive_bytes().len(),
        "manifestSha256": sha256_hex(pkg.manifest_json()),
        "runtimeSha256": sha256_hex(pkg.runtime_json()),
        "signatureSha256": pkg.signature_json().map(sha256_hex),
    }))
}

fn make_fingerprint_signer(seed: [u8; 32]) -> Result<Ed25519TestSigner, String> {
    let probe = Ed25519TestSigner::from_seed("probe", seed).map_err(|e| e.to_string())?;
    let key_id = probe.public_key_sha256();
    Ed25519TestSigner::from_seed(key_id, seed).map_err(|e| e.to_string())
}

fn build_f01_f02_boundaries_v10() -> Result<Project, String> {
    let mut root = Node::new(
        NodeId::new("n-root").map_err(|e| e.to_string())?,
        Element::Absolute {},
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);

    let mut lbl = Node::new(
        NodeId::new("n-lbl").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    lbl.layout.position = Some(Position { x: 16.0, y: 24.0 });
    lbl.layout.width = Size::fixed(240.0);
    lbl.layout.height = Size::fixed(36.0);
    lbl.properties
        .insert("text".into(), json!("F01/F02 Write Boundaries"));
    root.children.push(lbl);

    let screen = Screen {
        id: ScreenId::new("scr-main").map_err(|e| e.to_string())?,
        name: "Main".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Boundaries".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    let mut project = Project::new(
        ProjectId::new("prj-f01-f02").map_err(|e| e.to_string())?,
        "Write Policy Boundaries",
        screen,
    );

    let conn_id = ConnectionId::new("conn-opc").map_err(|e| e.to_string())?;
    project.connections.push(Connection {
        id: conn_id.clone(),
        name: "Boundaries OPC UA".into(),
        driver: DriverKind::OpcUa,
        endpoint: Some("opc.tcp://10.0.0.10:4840".into()),
        parameters: BTreeMap::from([
            ("securityPolicy".into(), json!("None")),
            ("securityMode".into(), json!("None")),
        ]),
        credential_ref: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.connections.push(ConnectionPolicy {
        connection: conn_id.clone(),
        driver: DriverKindV2::OpcUa,
        commissioning_allowed: false,
    });

    // Momentary lower boundary (100 ms) and upper boundary (5000 ms).
    for (id, name, addr, pulse, confirm) in [
        (
            "tag-pulse-min",
            "Cmd/PulseMin",
            "ns=2;s=PulseMin",
            100u32,
            false,
        ),
        (
            "tag-pulse-max",
            "Cmd/PulseMax",
            "ns=2;s=PulseMax",
            5_000u32,
            true,
        ),
    ] {
        let tid = TagId::new(id).map_err(|e| e.to_string())?;
        project.tags.push(Tag {
            id: tid.clone(),
            name: name.into(),
            data_type: DataType::Bool,
            connection: Some(conn_id.clone()),
            address: Some(addr.into()),
            access: TagAccess::ReadWrite,
            unit: None,
            range: None,
            initial_value: Some(json!(false)),
            scan_rate_ms: 250,
            description: None,
            extensions: BTreeMap::new(),
        });
        project.v2.industrial.tags.push(TagWritePolicy {
            tag: tid,
            command: CommandKind::Momentary,
            confirmation_required: confirm,
            critical: false,
            write_confirmed: true,
            pulse_ms: Some(pulse),
            limits: WriteLimits::default(),
        });
    }

    // Exact binary64 INT64 setpoint spanning [-2^53, 2^53 + 2] with step 2.
    let tid_i64 = TagId::new("tag-sp-i64").map_err(|e| e.to_string())?;
    project.tags.push(Tag {
        id: tid_i64.clone(),
        name: "Cmd/SetpointI64".into(),
        data_type: DataType::Int64,
        connection: Some(conn_id.clone()),
        address: Some("ns=2;s=SetpointI64".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(0_i64)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tid_i64,
        command: CommandKind::Setpoint,
        confirmation_required: true,
        critical: false,
        write_confirmed: true,
        pulse_ms: None,
        limits: WriteLimits {
            min: Some(serde_json::Number::from(-9_007_199_254_740_992_i64)),
            max: Some(serde_json::Number::from(9_007_199_254_740_994_i64)),
            step: Some(serde_json::Number::from(2_i64)),
        },
    });

    // Exact binary64 FLOAT64 setpoint without step rounding.
    let tid_f64 = TagId::new("tag-sp-f64").map_err(|e| e.to_string())?;
    project.tags.push(Tag {
        id: tid_f64.clone(),
        name: "Cmd/SetpointF64".into(),
        data_type: DataType::Float64,
        connection: Some(conn_id),
        address: Some("ns=2;s=SetpointF64".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(0.0)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tid_f64,
        command: CommandKind::Setpoint,
        confirmation_required: true,
        critical: false,
        write_confirmed: true,
        pulse_ms: None,
        limits: WriteLimits {
            min: Some(serde_json::Number::from_f64(-12.5).ok_or("min f64")?),
            max: Some(serde_json::Number::from_f64(12.5).ok_or("max f64")?),
            step: Some(serde_json::Number::from_f64(0.5).ok_or("step f64")?),
        },
    });

    Ok(project)
}

fn build_format3_nested_v2() -> Result<Project, String> {
    let mut title = Node::new(
        NodeId::new("n-title").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    title.name = Some("Header Title".into());
    title
        .properties
        .insert("text".into(), json!("Line 1 Control"));
    title.properties.insert("maxLines".into(), json!(1));
    title
        .properties
        .insert("overflow".into(), json!("ellipsis"));

    let mut status = Node::new(
        NodeId::new("n-status").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Indicator,
        },
    );
    status.name = Some("Pump Indicator".into());
    status
        .properties
        .insert("label".into(), json!("Pump Ready"));
    status.properties.insert("active".into(), json!(true));
    status.properties.insert("shape".into(), json!("circle"));
    status.properties.insert("blink".into(), json!(false));

    let mut start_btn = Node::new(
        NodeId::new("n-start-btn").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Button,
        },
    );
    start_btn.name = Some("Start Button".into());
    start_btn
        .properties
        .insert("text".into(), json!("Start Pump"));
    start_btn
        .properties
        .insert("behavior".into(), json!("action"));

    let mut toolbar = Node::new(
        NodeId::new("n-toolbar").map_err(|e| e.to_string())?,
        Element::Row {
            arrangement: Arrangement::SpaceBetween,
            alignment: CrossAlignment::Center,
            spacing: 8.0,
            wrap: false,
        },
    );
    toolbar.name = Some("Toolbar Row".into());
    toolbar.layout.padding = Insets::all(8.0);
    toolbar.children.push(status);
    toolbar.children.push(start_btn);

    let mut footer = Node::new(
        NodeId::new("n-footer").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    footer.name = Some("Footer Label".into());
    footer.properties.insert("text".into(), json!("Station A"));
    footer.properties.insert("maxLines".into(), json!(2));
    footer.properties.insert("overflow".into(), json!("clip"));

    let mut root = Node::new(
        NodeId::new("n-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 12.0,
            wrap: false,
        },
    );
    root.name = Some("Root Column".into());
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);
    root.layout.padding = Insets::all(16.0);
    root.children.push(title);
    root.children.push(toolbar);
    root.children.push(footer);

    let screen = Screen {
        id: ScreenId::new("scr-overview").map_err(|e| e.to_string())?,
        name: "Overview".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Line 1 Overview".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    let mut project = Project::new(
        ProjectId::new("prj-p2-nested").map_err(|e| e.to_string())?,
        "Nested Layout P2",
        screen,
    );
    project.metadata.description =
        Some("Synthetic REUSE-04 P2 canonical schema-v2 nested layout fixture".into());
    Ok(project)
}

fn build_format3_parity_nested_flow() -> Result<Project, String> {
    let mut header = Node::new(
        NodeId::new("n-header").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    header.layout.width = Size::fill();
    header.layout.height = Size::fixed(40.0);
    header
        .properties
        .insert("text".into(), json!("Line 1 Control"));
    header.properties.insert("maxLines".into(), json!(1));
    header
        .properties
        .insert("overflow".into(), json!("ellipsis"));

    let mut ind = Node::new(
        NodeId::new("n-ind").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Indicator,
        },
    );
    ind.layout.width = Size::fill();
    ind.layout.height = Size::fixed(36.0);
    ind.properties.insert("label".into(), json!("Pump Ready"));
    ind.properties.insert("active".into(), json!(true));
    ind.properties.insert("shape".into(), json!("circle"));

    let mut btn = Node::new(
        NodeId::new("n-btn").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Button,
        },
    );
    btn.layout.width = Size::fixed(140.0);
    btn.layout.height = Size::fixed(40.0);
    btn.layout.cross_align = Some(CrossAlignment::Center);
    btn.properties.insert("text".into(), json!("Start"));
    btn.properties.insert("behavior".into(), json!("action"));

    let mut left_card = Node::new(
        NodeId::new("n-left-card").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 8.0,
            wrap: false,
        },
    );
    left_card.layout.width = Size::fixed(200.0);
    left_card.layout.height = Size::fill();
    left_card.layout.padding = Insets::all(10.0);
    left_card.children.push(ind);
    left_card.children.push(btn);

    let mut top_rect = Node::new(
        NodeId::new("n-top-rect").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    top_rect.layout.width = Size::fill();
    top_rect.layout.height = Size::fixed(50.0);

    let mut hidden_rect = Node::new(
        NodeId::new("n-hidden-rect").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    hidden_rect.layout.width = Size::fill();
    hidden_rect.layout.height = Size::fixed(30.0);
    hidden_rect.layout.visibility = Visibility::Hidden;

    let mut collapsed_rect = Node::new(
        NodeId::new("n-collapsed-rect").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    collapsed_rect.layout.width = Size::fill();
    collapsed_rect.layout.height = Size::fixed(80.0);
    collapsed_rect.layout.visibility = Visibility::Collapsed;

    let mut bottom_rect = Node::new(
        NodeId::new("n-bottom-rect").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    bottom_rect.layout.width = Size::Fill { fraction: 0.5 };
    bottom_rect.layout.height = Size::fixed(40.0);
    bottom_rect.layout.cross_align = Some(CrossAlignment::End);

    let mut right_pane = Node::new(
        NodeId::new("n-right-pane").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::SpaceBetween,
            alignment: CrossAlignment::Start,
            spacing: 0.0,
            wrap: false,
        },
    );
    right_pane.layout.weight = Some(1.0);
    right_pane.layout.height = Size::fill();
    right_pane.layout.padding = Insets::all(10.0);
    right_pane.children.push(top_rect);
    right_pane.children.push(hidden_rect);
    right_pane.children.push(collapsed_rect);
    right_pane.children.push(bottom_rect);

    let mut main_row = Node::new(
        NodeId::new("n-main-row").map_err(|e| e.to_string())?,
        Element::Row {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Center,
            spacing: 12.0,
            wrap: false,
        },
    );
    main_row.layout.width = Size::fill();
    main_row.layout.weight = Some(1.0);
    main_row.layout.padding = Insets::all(8.0);
    main_row.children.push(left_card);
    main_row.children.push(right_pane);

    let mut footer = Node::new(
        NodeId::new("n-footer").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    footer.layout.width = Size::fill();
    footer.layout.height = Size::fixed(28.0);
    footer.properties.insert("text".into(), json!("Station A"));
    footer.properties.insert("maxLines".into(), json!(1));
    footer.properties.insert("overflow".into(), json!("clip"));

    let mut root = Node::new(
        NodeId::new("n-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 12.0,
            wrap: false,
        },
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);
    root.layout.padding = Insets::all(16.0);
    root.children.push(header);
    root.children.push(main_row);
    root.children.push(footer);

    let screen = Screen {
        id: ScreenId::new("scr-nested-flow").map_err(|e| e.to_string())?,
        name: "Nested Flow".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Nested Flow Parity".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    Ok(Project::new(
        ProjectId::new("prj-parity-flow").map_err(|e| e.to_string())?,
        "Parity Nested Flow",
        screen,
    ))
}

fn build_format3_parity_box_absolute() -> Result<Project, String> {
    let mut bg = Node::new(
        NodeId::new("n-bg-panel").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    bg.layout.width = Size::fill();
    bg.layout.height = Size::fill();

    let mut badge = Node::new(
        NodeId::new("n-centered-badge").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Ellipse,
        },
    );
    badge.layout.width = Size::fixed(80.0);
    badge.layout.height = Size::fixed(80.0);
    badge.layout.z_index = 2;

    let mut abs_a = Node::new(
        NodeId::new("n-abs-a").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    abs_a.layout.width = Size::fixed(90.0);
    abs_a.layout.height = Size::fixed(50.0);
    abs_a.layout.position = Some(Position { x: 15.0, y: 25.0 });

    let mut abs_b = Node::new(
        NodeId::new("n-abs-b").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::NumericDisplay,
        },
    );
    abs_b.layout.width = Size::fixed(110.0);
    abs_b.layout.height = Size::fixed(40.0);
    abs_b.layout.position = Some(Position { x: 160.0, y: 110.0 });

    let mut abs_overflow = Node::new(
        NodeId::new("n-abs-overflow").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    abs_overflow.layout.width = Size::fixed(120.0);
    abs_overflow.layout.height = Size::fixed(60.0);
    abs_overflow.layout.position = Some(Position { x: 240.0, y: 170.0 });

    let mut abs_layer = Node::new(
        NodeId::new("n-abs-layer").map_err(|e| e.to_string())?,
        Element::Absolute {},
    );
    abs_layer.layout.width = Size::fixed(300.0);
    abs_layer.layout.height = Size::fixed(200.0);
    abs_layer.layout.clip = true;
    abs_layer.layout.z_index = 1;
    abs_layer.children.push(abs_a);
    abs_layer.children.push(abs_b);
    abs_layer.children.push(abs_overflow);

    let mut root = Node::new(
        NodeId::new("n-box-root").map_err(|e| e.to_string())?,
        Element::Box {
            content_alignment: Alignment::Center,
        },
    );
    root.layout.width = Size::fixed(600.0);
    root.layout.height = Size::fixed(400.0);
    root.layout.padding = Insets::all(20.0);
    root.layout.clip = true;
    root.children.push(bg);
    root.children.push(abs_layer);
    root.children.push(badge);

    let screen = Screen {
        id: ScreenId::new("scr-box-abs").map_err(|e| e.to_string())?,
        name: "Box Absolute".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Box and Absolute Parity".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    Ok(Project::new(
        ProjectId::new("prj-parity-box-abs").map_err(|e| e.to_string())?,
        "Parity Box Absolute",
        screen,
    ))
}

fn build_format3_parity_responsive() -> Result<Project, String> {
    let mut banner = Node::new(
        NodeId::new("n-resp-banner").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    banner.layout.width = Size::fill();
    banner.layout.height = Size::fixed(48.0);

    let mut nav = Node::new(
        NodeId::new("n-resp-nav").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    nav.layout.width = Size::fixed(120.0);
    nav.layout.height = Size::fill();

    let mut top = Node::new(
        NodeId::new("n-resp-top").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    top.layout.width = Size::fill();
    top.layout.weight = Some(1.0);

    let mut bottom = Node::new(
        NodeId::new("n-resp-bottom").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    bottom.layout.width = Size::Fill { fraction: 0.5 };
    bottom.layout.height = Size::fixed(60.0);
    bottom.layout.cross_align = Some(CrossAlignment::Center);

    let mut content = Node::new(
        NodeId::new("n-resp-content").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 8.0,
            wrap: false,
        },
    );
    content.layout.weight = Some(2.0);
    content.layout.height = Size::fill();
    content.children.push(top);
    content.children.push(bottom);

    let mut aside = Node::new(
        NodeId::new("n-resp-aside").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Gauge,
        },
    );
    aside.layout.weight = Some(1.0);
    aside.layout.height = Size::fill();
    aside.layout.min_width = Some(80.0);
    aside.layout.max_width = Some(260.0);

    let mut body = Node::new(
        NodeId::new("n-resp-body").map_err(|e| e.to_string())?,
        Element::Row {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 10.0,
            wrap: false,
        },
    );
    body.layout.width = Size::fill();
    body.layout.weight = Some(1.0);
    body.children.push(nav);
    body.children.push(content);
    body.children.push(aside);

    let mut root = Node::new(
        NodeId::new("n-resp-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 10.0,
            wrap: false,
        },
    );
    root.layout.width = Size::fill();
    root.layout.height = Size::fill();
    root.layout.padding = Insets::all(12.0);
    root.children.push(banner);
    root.children.push(body);

    let screen = Screen {
        id: ScreenId::new("scr-responsive").map_err(|e| e.to_string())?,
        name: "Responsive".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Responsive Viewports Parity".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    Ok(Project::new(
        ProjectId::new("prj-parity-responsive").map_err(|e| e.to_string())?,
        "Parity Responsive",
        screen,
    ))
}

fn build_format3_phase3_industrial_live() -> Result<(Project, BTreeMap<String, Vec<u8>>), String> {
    let conn_id = ConnectionId::new("conn-loop").map_err(|e| e.to_string())?;
    let tag_run = TagId::new("tag-running").map_err(|e| e.to_string())?;
    let tag_sp = TagId::new("tag-setpoint").map_err(|e| e.to_string())?;
    let tag_mode = TagId::new("tag-auto-mode").map_err(|e| e.to_string())?;
    let tag_temp = TagId::new("tag-temp").map_err(|e| e.to_string())?;
    let res_logo = ResourceId::new("res-logo").map_err(|e| e.to_string())?;
    let scr_main_id = ScreenId::new("scr-main").map_err(|e| e.to_string())?;
    let scr_detail_id = ScreenId::new("scr-detail").map_err(|e| e.to_string())?;

    let mut header = Node::new(
        NodeId::new("n-title").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    header.layout.width = Size::fill();
    header.layout.height = Size::fixed(40.0);
    header
        .properties
        .insert("text".into(), json!({"textKey": "title.main"}));

    let mut logo = Node::new(
        NodeId::new("n-logo").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Image,
        },
    );
    logo.layout.width = Size::fixed(32.0);
    logo.layout.height = Size::fixed(32.0);
    logo.properties.insert("source".into(), json!("res-logo"));

    let mut ind_run = Node::new(
        NodeId::new("n-run-ind").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Indicator,
        },
    );
    ind_run.layout.width = Size::fixed(180.0);
    ind_run.layout.height = Size::fixed(36.0);
    ind_run
        .properties
        .insert("label".into(), json!({"textKey": "label.pump"}));
    ind_run.bindings.push(PropertyBinding {
        property: "active".into(),
        source: BindingSource::Tag(tag_run.clone()),
        member: None,
        mode: BindingMode::Read,
        transform: None,
    });

    let mut temp_disp = Node::new(
        NodeId::new("n-temp-disp").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::NumericDisplay,
        },
    );
    temp_disp.layout.width = Size::fixed(140.0);
    temp_disp.layout.height = Size::fixed(36.0);
    temp_disp.bindings.push(PropertyBinding {
        property: "value".into(),
        source: BindingSource::Tag(tag_temp.clone()),
        member: None,
        mode: BindingMode::Read,
        transform: None,
    });

    let mut start_btn = Node::new(
        NodeId::new("n-start-btn").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Button,
        },
    );
    start_btn.layout.width = Size::fixed(140.0);
    start_btn.layout.height = Size::fixed(40.0);
    start_btn
        .properties
        .insert("text".into(), json!({"textKey": "btn.start"}));
    start_btn
        .properties
        .insert("behavior".into(), json!("momentary"));
    start_btn.events.push(EventHandler {
        event: EventKind::Click,
        confirm: None,
        actions: vec![Action::WriteTag {
            target: TagRef::Tag(tag_run.clone()),
            member: None,
            value: json!(true),
        }],
    });

    let mut nav_btn = Node::new(
        NodeId::new("n-nav-detail").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Button,
        },
    );
    nav_btn.layout.width = Size::fixed(140.0);
    nav_btn.layout.height = Size::fixed(40.0);
    nav_btn
        .properties
        .insert("text".into(), json!({"textKey": "btn.details"}));
    nav_btn.events.push(EventHandler {
        event: EventKind::Click,
        confirm: None,
        actions: vec![Action::Navigate {
            screen: scr_detail_id.clone(),
        }],
    });

    let mut root = Node::new(
        NodeId::new("n-main-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 10.0,
            wrap: false,
        },
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);
    root.layout.padding = Insets::all(16.0);
    root.children
        .extend([header, logo, ind_run, temp_disp, start_btn, nav_btn]);

    let scr_main = Screen {
        id: scr_main_id.clone(),
        name: "Main".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Plant Main".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };

    let mut detail_lbl = Node::new(
        NodeId::new("n-detail-lbl").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    detail_lbl.layout.width = Size::fill();
    detail_lbl.layout.height = Size::fixed(40.0);
    detail_lbl
        .properties
        .insert("text".into(), json!({"textKey": "title.detail"}));

    let mut back_btn = Node::new(
        NodeId::new("n-back-btn").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Button,
        },
    );
    back_btn.layout.width = Size::fixed(120.0);
    back_btn.layout.height = Size::fixed(40.0);
    back_btn.properties.insert("text".into(), json!("Back"));
    back_btn.events.push(EventHandler {
        event: EventKind::Click,
        confirm: None,
        actions: vec![Action::Navigate {
            screen: scr_main_id,
        }],
    });

    let mut detail_root = Node::new(
        NodeId::new("n-detail-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 12.0,
            wrap: false,
        },
    );
    detail_root.layout.width = Size::fixed(800.0);
    detail_root.layout.height = Size::fixed(480.0);
    detail_root.layout.padding = Insets::all(16.0);
    detail_root.children.extend([detail_lbl, back_btn]);

    let scr_detail = Screen {
        id: scr_detail_id,
        name: "Detail".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Plant Detail".into())),
        design_profile: None,
        events: Vec::new(),
        root: detail_root,
        extensions: BTreeMap::new(),
    };

    let mut project = Project::new(
        ProjectId::new("prj-phase3-live").map_err(|e| e.to_string())?,
        "Phase3 Industrial Live",
        scr_main,
    );
    project.screens.push(scr_detail);

    project.connections.push(Connection {
        id: conn_id.clone(),
        name: "Simulated Loopback PLC".into(),
        driver: DriverKind::Simulator,
        endpoint: None,
        parameters: BTreeMap::new(),
        credential_ref: None,
        extensions: BTreeMap::new(),
    });
    project.v2.industrial.connections.push(ConnectionPolicy {
        connection: conn_id.clone(),
        driver: DriverKindV2::Loopback,
        commissioning_allowed: false,
    });

    project.tags.push(Tag {
        id: tag_run.clone(),
        name: "Pump/Running".into(),
        data_type: DataType::Bool,
        connection: Some(conn_id.clone()),
        address: Some("pump.running".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(false)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: tag_sp.clone(),
        name: "Pump/Setpoint".into(),
        data_type: DataType::Float64,
        connection: Some(conn_id.clone()),
        address: Some("pump.setpoint".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(2.5)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: tag_mode.clone(),
        name: "Pump/AutoMode".into(),
        data_type: DataType::Bool,
        connection: Some(conn_id.clone()),
        address: Some("pump.autoMode".into()),
        access: TagAccess::ReadWrite,
        unit: None,
        range: None,
        initial_value: Some(json!(true)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });
    project.tags.push(Tag {
        id: tag_temp.clone(),
        name: "Pump/Temp".into(),
        data_type: DataType::Float64,
        connection: Some(conn_id),
        address: Some("pump.temp".into()),
        access: TagAccess::Read,
        unit: None,
        range: None,
        initial_value: Some(json!(42.5)),
        scan_rate_ms: 250,
        description: None,
        extensions: BTreeMap::new(),
    });

    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tag_run,
        command: CommandKind::Momentary,
        confirmation_required: false,
        critical: false,
        write_confirmed: true,
        pulse_ms: Some(500),
        limits: WriteLimits::default(),
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tag_mode,
        command: CommandKind::Maintained,
        confirmation_required: true,
        critical: false,
        write_confirmed: true,
        pulse_ms: None,
        limits: WriteLimits::default(),
    });
    project.v2.industrial.tags.push(TagWritePolicy {
        tag: tag_sp,
        command: CommandKind::Setpoint,
        confirmation_required: true,
        critical: false,
        write_confirmed: true,
        pulse_ms: None,
        limits: WriteLimits {
            min: Some(serde_json::Number::from_f64(-12.5).ok_or("min")?),
            max: Some(serde_json::Number::from_f64(12.5).ok_or("max")?),
            step: Some(serde_json::Number::from_f64(0.5).ok_or("step")?),
        },
    });

    let perm_op = PermissionId::new("perm-operate").map_err(|e| e.to_string())?;
    let role_op = RoleId::new("role-operator").map_err(|e| e.to_string())?;
    project.v2.industrial.security = SecurityPolicy {
        permissions: vec![Permission {
            id: perm_op.clone(),
            name: "Operate".into(),
        }],
        roles: vec![Role {
            id: role_op,
            name: "Operator".into(),
            permissions: vec![perm_op],
        }],
        ..SecurityPolicy::default()
    };

    project.localization.default_locale = "en".into();
    project.localization.locales = vec!["en".into(), "de".into()];
    project.localization.strings.insert(
        "title.main".into(),
        BTreeMap::from([
            ("en".into(), "Pump Station Main".into()),
            ("de".into(), "Pumpstation Hauptbild".into()),
        ]),
    );
    project.localization.strings.insert(
        "title.detail".into(),
        BTreeMap::from([
            ("en".into(), "Pump Diagnostics".into()),
            ("de".into(), "Pumpendiagnose".into()),
        ]),
    );
    project.localization.strings.insert(
        "label.pump".into(),
        BTreeMap::from([
            ("en".into(), "Pump Running".into()),
            ("de".into(), "Pumpe Laeuft".into()),
        ]),
    );
    project.localization.strings.insert(
        "btn.start".into(),
        BTreeMap::from([
            ("en".into(), "Start".into()),
            ("de".into(), "Starten".into()),
        ]),
    );
    project.localization.strings.insert(
        "btn.details".into(),
        BTreeMap::from([
            ("en".into(), "Details".into()),
            ("de".into(), "Details DE".into()),
        ]),
    );

    project.themes.push(Theme {
        id: ThemeId::new("theme-dark").map_err(|e| e.to_string())?,
        name: "Industrial Dark".into(),
        dark: true,
        colors: BTreeMap::from([
            ("surface".into(), "#0F172A".into()),
            ("accent".into(), "#2563EB".into()),
            ("onSurface".into(), "#F8FAFC".into()),
        ]),
        typography: BTreeMap::new(),
        metrics: BTreeMap::new(),
    });

    project.resources.push(Resource {
        id: res_logo,
        kind: ResourceKind::Image,
        media_type: Some("image/png".into()),
        path: "assets/res-logo.png".into(),
        sha256: Some(sha256_hex(VALID_PNG)),
        extensions: BTreeMap::new(),
    });
    let resources = BTreeMap::from([("res-logo".into(), VALID_PNG.to_vec())]);

    Ok((project, resources))
}

fn build_format3_phase3_layouts_full() -> Result<Project, String> {
    let def_id = ComponentDefinitionId::new("def-status-card").map_err(|e| e.to_string())?;
    let mut def_lbl = Node::new(
        NodeId::new("n-def-lbl").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Text,
        },
    );
    def_lbl.layout.width = Size::fill();
    def_lbl.layout.height = Size::fixed(24.0);
    def_lbl.properties.insert("text".into(), json!("Card"));
    let mut def_root = Node::new(
        NodeId::new("n-def-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 4.0,
            wrap: false,
        },
    );
    def_root.layout.width = Size::fill();
    def_root.layout.height = Size::fill();
    def_root.children.push(def_lbl);
    let comp_def = ComponentDefinition {
        id: def_id.clone(),
        name: "Status Card".into(),
        description: None,
        category: None,
        parameters: Vec::new(),
        root: def_root,
        extensions: BTreeMap::new(),
    };

    // 1. Grid (2 columns: fixed 160 + 1fr; 2 rows: fixed 60 + 1fr; gaps 10/8)
    let mut g_a = Node::new(
        NodeId::new("n-grid-a").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    g_a.layout.width = Size::fill();
    g_a.layout.height = Size::fill();
    g_a.layout.grid_cell = Some(GridCell {
        column: 0,
        row: 0,
        column_span: 1,
        row_span: 1,
    });

    let mut g_b = Node::new(
        NodeId::new("n-grid-b").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    g_b.layout.width = Size::fill();
    g_b.layout.height = Size::fill();
    g_b.layout.grid_cell = Some(GridCell {
        column: 1,
        row: 0,
        column_span: 1,
        row_span: 1,
    });

    let mut g_span = Node::new(
        NodeId::new("n-grid-span").map_err(|e| e.to_string())?,
        Element::Instance {
            definition: def_id,
            parameters: BTreeMap::new(),
        },
    );
    g_span.layout.width = Size::fill();
    g_span.layout.height = Size::fill();
    g_span.layout.grid_cell = Some(GridCell {
        column: 0,
        row: 1,
        column_span: 2,
        row_span: 1,
    });

    let mut grid = Node::new(
        NodeId::new("n-grid").map_err(|e| e.to_string())?,
        Element::Grid {
            columns: vec![
                Track::Fixed { value: 160.0 },
                Track::Fraction { weight: 1.0 },
            ],
            rows: vec![
                Track::Fixed { value: 60.0 },
                Track::Fraction { weight: 1.0 },
            ],
            column_gap: 10.0,
            row_gap: 8.0,
        },
    );
    grid.layout.width = Size::fill();
    grid.layout.height = Size::fixed(160.0);
    grid.children.extend([g_a, g_b, g_span]);

    // 2. Wrapped Row (3 items of 160x32 with spacing 8 inside 360px -> wraps to 2 rows!)
    let mut wrap_items = Vec::new();
    for i in 1..=3 {
        let mut item = Node::new(
            NodeId::new(format!("n-wrap-{i}")).map_err(|e| e.to_string())?,
            Element::Component {
                kind: ComponentKind::Rectangle,
            },
        );
        item.layout.width = Size::fixed(160.0);
        item.layout.height = Size::fixed(32.0);
        wrap_items.push(item);
    }
    let mut wrap_row = Node::new(
        NodeId::new("n-wrap-row").map_err(|e| e.to_string())?,
        Element::Row {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 8.0,
            wrap: true,
        },
    );
    wrap_row.layout.width = Size::fixed(360.0);
    wrap_row.layout.height = Size::fixed(80.0);
    wrap_row.children = wrap_items;

    // 3. Scroll container (vertical, 360x100 viewport over 200px child)
    let mut scroll_child = Node::new(
        NodeId::new("n-scroll-inner").map_err(|e| e.to_string())?,
        Element::Component {
            kind: ComponentKind::Rectangle,
        },
    );
    scroll_child.layout.width = Size::fill();
    scroll_child.layout.height = Size::fixed(200.0);
    let mut scroll = Node::new(
        NodeId::new("n-scroll").map_err(|e| e.to_string())?,
        Element::Scroll {
            direction: ScrollDirection::Vertical,
        },
    );
    scroll.layout.width = Size::fixed(360.0);
    scroll.layout.height = Size::fixed(100.0);
    scroll.layout.clip = true;
    scroll.children.push(scroll_child);

    let mut root = Node::new(
        NodeId::new("n-full-root").map_err(|e| e.to_string())?,
        Element::Column {
            arrangement: Arrangement::Start,
            alignment: CrossAlignment::Start,
            spacing: 12.0,
            wrap: false,
        },
    );
    root.layout.width = Size::fixed(800.0);
    root.layout.height = Size::fixed(480.0);
    root.layout.padding = Insets::all(16.0);
    root.children.extend([grid, wrap_row, scroll]);

    let screen = Screen {
        id: ScreenId::new("scr-layouts-full").map_err(|e| e.to_string())?,
        name: "Full Layouts".into(),
        kind: ScreenKind::Page,
        title: Some(LocalizedText::Literal("Grid Scroll Instance Wrap".into())),
        design_profile: None,
        events: Vec::new(),
        root,
        extensions: BTreeMap::new(),
    };
    let mut project = Project::new(
        ProjectId::new("prj-phase3-layouts").map_err(|e| e.to_string())?,
        "Phase3 Layouts Full",
        screen,
    );
    project.components.push(comp_def);
    Ok(project)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let out_dir = args.first().map(PathBuf::from).ok_or(
        "usage: emit_interop_fixtures <output-dir> [--f01-f02-boundaries] [--format3-nested]",
    )?;
    let include_boundaries = args.iter().skip(1).any(|a| a == "--f01-f02-boundaries");
    let include_format3 = args.iter().skip(1).any(|a| a == "--format3-nested");
    let include_parity = args.iter().skip(1).any(|a| a == "--format3-parity");
    let include_phase3 = args.iter().skip(1).any(|a| a == "--format3-phase3");
    fs::create_dir_all(&out_dir)?;

    let tv1 = make_fingerprint_signer(TV1_SEED)?;
    let tv2 = make_fingerprint_signer(TV2_SEED)?;

    // 1. Minimal v2 project (SIMULATED)
    let minimal = load_project(include_str!(
        "../../project-model/fixtures/valid/minimal.hmi.json"
    ))?
    .project;
    let minimal_compiled = compile_project(&minimal, &BTreeMap::new(), CompileOptions::default())?;
    let sim_settings = RuntimeSettings::default();

    let min_v1 = build_unsigned_package(
        &minimal_compiled,
        sim_settings,
        UnsignedPackageMeta {
            version: "1.0.0".into(),
            created_at_ms: 1_700_000_000_000,
            created_by: "reuse-04-p1-interop".into(),
        },
        Compression::Deflated,
    )?;
    let min_v2_seq1 = build_signed_package(
        &minimal_compiled,
        sim_settings,
        SignedPackageMeta {
            version: "1.0.0".into(),
            created_at_ms: 1_700_000_000_000,
            created_by: "reuse-04-p1-interop".into(),
            sequence: 1,
        },
        &tv1,
        Compression::Deflated,
    )?;
    let min_v2_seq2 = build_signed_package(
        &minimal_compiled,
        sim_settings,
        SignedPackageMeta {
            version: "1.0.1".into(),
            created_at_ms: 1_700_000_000_500,
            created_by: "reuse-04-p1-interop".into(),
            sequence: 2,
        },
        &tv1,
        Compression::Deflated,
    )?;
    let min_v2_untrusted = build_signed_package(
        &minimal_compiled,
        sim_settings,
        SignedPackageMeta {
            version: "1.0.2".into(),
            created_at_ms: 1_700_000_000_900,
            created_by: "reuse-04-p1-interop".into(),
            sequence: 3,
        },
        &tv2,
        Compression::Deflated,
    )?;

    // 2. Industrial LIVE v10 project with B5-07 verified PNG/JPEG/SVG assets
    let (industrial, industrial_res) = build_industrial_live_v10()?;
    let industrial_compiled = compile_project(
        &industrial,
        &industrial_res,
        CompileOptions {
            mode: CompileMode::ProductionLive,
            ..CompileOptions::default()
        },
    )?;
    let live_settings = RuntimeSettings {
        values: RuntimeValues::Live,
        full_screen: false,
        status_bar: true,
        keep_screen_on: false,
    };

    let ind_v1 = build_unsigned_package(
        &industrial_compiled,
        live_settings,
        UnsignedPackageMeta {
            version: "2.0.0".into(),
            created_at_ms: 1_700_000_001_000,
            created_by: "reuse-04-p1-interop".into(),
        },
        Compression::Deflated,
    )?;
    let ind_v2_seq1 = build_signed_package(
        &industrial_compiled,
        live_settings,
        SignedPackageMeta {
            version: "2.0.0".into(),
            created_at_ms: 1_700_000_001_000,
            created_by: "reuse-04-p1-interop".into(),
            sequence: 1,
        },
        &tv1,
        Compression::Deflated,
    )?;
    let ind_v2_seq2 = build_signed_package(
        &industrial_compiled,
        live_settings,
        SignedPackageMeta {
            version: "2.0.1".into(),
            created_at_ms: 1_700_000_001_500,
            created_by: "reuse-04-p1-interop".into(),
            sequence: 2,
        },
        &tv1,
        Compression::Deflated,
    )?;

    let mut packages = vec![
        write_pkg(&out_dir, "minimal_v2_unsigned.hmipkg", &min_v1)?,
        write_pkg(&out_dir, "minimal_v2_signed_seq1.hmipkg", &min_v2_seq1)?,
        write_pkg(&out_dir, "minimal_v2_signed_seq2.hmipkg", &min_v2_seq2)?,
        write_pkg(
            &out_dir,
            "minimal_v2_signed_untrusted.hmipkg",
            &min_v2_untrusted,
        )?,
        write_pkg(&out_dir, "industrial_live_v10_unsigned.hmipkg", &ind_v1)?,
        write_pkg(
            &out_dir,
            "industrial_live_v10_signed_seq1.hmipkg",
            &ind_v2_seq1,
        )?,
        write_pkg(
            &out_dir,
            "industrial_live_v10_signed_seq2.hmipkg",
            &ind_v2_seq2,
        )?,
    ];

    if include_boundaries {
        let boundaries = build_f01_f02_boundaries_v10()?;
        let boundaries_compiled = compile_project(
            &boundaries,
            &BTreeMap::new(),
            CompileOptions {
                mode: CompileMode::ProductionLive,
                ..CompileOptions::default()
            },
        )?;
        let boundaries_pkg = build_signed_package(
            &boundaries_compiled,
            live_settings,
            SignedPackageMeta {
                version: "2.1.0".into(),
                created_at_ms: 1_700_000_002_000,
                created_by: "reuse-04-p1-interop".into(),
                sequence: 1,
            },
            &tv1,
            Compression::Deflated,
        )?;
        packages.push(write_pkg(
            &out_dir,
            "f01_f02_boundaries_v10_signed_seq1.hmipkg",
            &boundaries_pkg,
        )?);
    }

    if include_format3 {
        let nested_v2 = build_format3_nested_v2()?;
        let nested_signed = build_canonical_signed_package(
            &nested_v2,
            sim_settings,
            SignedPackageMeta {
                version: "3.0.0".into(),
                created_at_ms: 1_700_000_003_000,
                created_by: "reuse-04-p2-interop".into(),
                sequence: 1,
            },
            &tv1,
            Compression::Deflated,
        )?;
        let nested_unsigned = build_canonical_unsigned_package(
            &nested_v2,
            sim_settings,
            UnsignedPackageMeta {
                version: "3.0.0".into(),
                created_at_ms: 1_700_000_003_000,
                created_by: "reuse-04-p2-interop".into(),
            },
            Compression::Deflated,
        )?;
        packages.push(write_pkg(
            &out_dir,
            "format3_nested_v2_signed_seq1.hmipkg",
            &nested_signed,
        )?);
        packages.push(write_pkg(
            &out_dir,
            "format3_nested_v2_unsigned.hmipkg",
            &nested_unsigned,
        )?);
    }

    if include_parity {
        for (file_name, proj, seq) in [
            (
                "format3_parity_nested_flow.hmipkg",
                build_format3_parity_nested_flow()?,
                1_i64,
            ),
            (
                "format3_parity_box_absolute.hmipkg",
                build_format3_parity_box_absolute()?,
                2_i64,
            ),
            (
                "format3_parity_responsive.hmipkg",
                build_format3_parity_responsive()?,
                3_i64,
            ),
        ] {
            let built = build_canonical_signed_package(
                &proj,
                sim_settings,
                SignedPackageMeta {
                    version: "3.1.0".into(),
                    created_at_ms: 1_700_000_005_000 + seq * 100,
                    created_by: "reuse-04-p2-parity".into(),
                    sequence: seq,
                },
                &tv1,
                Compression::Deflated,
            )?;
            packages.push(write_pkg(&out_dir, file_name, &built)?);
        }
    }

    if include_phase3 {
        let (live_proj, live_res) = build_format3_phase3_industrial_live()?;
        let _ = hmi_project_model::save_project(&live_proj)
            .map_err(|e| format!("phase3 live_proj validation failed: {e:?}"))?;
        let live_pkg = build_canonical_signed_package_with_resources(
            &live_proj,
            &live_res,
            live_settings,
            SignedPackageMeta {
                version: "3.2.0".into(),
                created_at_ms: 1_700_000_006_000,
                created_by: "reuse-04-p2-phase3".into(),
                sequence: 1,
            },
            &tv1,
            Compression::Deflated,
            false,
        )?;
        let layouts_proj = build_format3_phase3_layouts_full()?;
        let _ = hmi_project_model::save_project(&layouts_proj)
            .map_err(|e| format!("phase3 layouts_proj validation failed: {e:?}"))?;
        let layouts_pkg = build_canonical_signed_package(
            &layouts_proj,
            sim_settings,
            SignedPackageMeta {
                version: "3.2.0".into(),
                created_at_ms: 1_700_000_006_100,
                created_by: "reuse-04-p2-phase3".into(),
                sequence: 1,
            },
            &tv1,
            Compression::Deflated,
        )?;
        packages.push(write_pkg(
            &out_dir,
            "format3_phase3_industrial_live.hmipkg",
            &live_pkg,
        )?);
        packages.push(write_pkg(
            &out_dir,
            "format3_phase3_layouts_full.hmipkg",
            &layouts_pkg,
        )?);
    }

    let meta = json!({
        "keys": {
            "tv1": {
                "seedHex": hex_encode(&TV1_SEED),
                "publicKeyHex": hex_encode(&tv1.public_key_bytes()),
                "publicKeyBase64": STANDARD.encode(tv1.public_key_bytes()),
                "keyId": tv1.public_key_sha256(),
            },
            "tv2": {
                "seedHex": hex_encode(&TV2_SEED),
                "publicKeyHex": hex_encode(&tv2.public_key_bytes()),
                "publicKeyBase64": STANDARD.encode(tv2.public_key_bytes()),
                "keyId": tv2.public_key_sha256(),
            }
        },
        "packages": packages,
    });
    fs::write(
        out_dir.join("fixtures-meta.json"),
        serde_json::to_vec_pretty(&meta)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&meta)?);
    Ok(())
}
