# Runtime Packages — REUSE-04 P1 Specification, O-8 Signing & B5-07 Raster Gate

This document records the engineering specification, reproducible golden fixtures, O-8 signing investigation, B5-07 bounded raster consumer gate, and verified access gaps for **REUSE-04 P1** (format-1/2 `.hmipkg` runtime packages from frozen canonical schema v2).

## 1. Pinned Private Runtime Baseline & Verified Access Gaps

- **Pinned private runtime baseline (from repository records):**
  - `docs/reuse/AUDIT_SUMMARY.md`, `docs/reuse/DEPLOYMENT_AND_PUBLISHING.md`, and `docs/reuse/REUSE_VALIDATION_PLAN.md` pin HMI Forge commit `92a612d104693800d7119ee4dc0114636b19002f` (defining format-1/2 `RuntimePackages.kt`, Tink Ed25519 signing from `RT-01C.3a` PR #48, and `PackageAdmission`) and sanitized fixture merge `03a5887d1d763c936e5377741ee472680b700085` (PR #57).
- **Verified Gap 1 — Private Kotlin repository unavailable in this environment:**
  - `gh repo view kandyman991/hmiforge` returns `GraphQL: Resource not accessible by integration (repository)` and no private checkout exists locally.
  - Consequently, the actual private Kotlin `RuntimePackages.build` serializer and `PackageAdmission` verifier could not be executed in this workspace.
  - No private source, customer projects, credentials, or real signing keys have been transferred into this public repository or CI.
- **Verified Gap 2 — Android API 26 test target unavailable in this environment:**
  - `/opt/android-sdk` provides `platforms/android-34..36`, `build-tools/33.0.2..35.0.0`, `cmdline-tools`, and `platform-tools/adb`, but has no Android `emulator` binary, no `android-26` platform/system image, no attached Android device, and no private `runtime-android` Gradle project.
- **P1 work validated independently:**
  - Byte-for-byte differential verification against the public JDK 21 golden generator (`RuntimePackageFixture.java`), independent transport decoding via `hmi-legacy-import::package::decode_runtime_package`, deterministic canonical schema v2 compilation (`crates/runtime-package`), official RFC 8032 Ed25519 vector verification, and full B5-07 raster consumer gating across `legacy-import`, `engineering-core`, `src-tauri`, and `runtime-package`.

## 2. Reproducible Synthetic Golden Fixtures

The public synthetic JDK 21 fixture generator lives at `crates/legacy-import/tests/fixtures/RuntimePackageFixture.java` (verified against OpenJDK `21.0.13`).

### Reproduction command
```bash
cd crates/legacy-import/tests/fixtures
TZ=UTC java RuntimePackageFixture.java
```

### Verified byte-for-byte outputs
| Fixture | Format | Size | `packageId` | Archive SHA-256 |
| --- | --- | ---: | --- | --- |
| `runtime-unsigned-java.synthetic` | 1 (unsigned) | 935 B | `0dacc3d7e07de017ae6d963ff6414d5f4c0688457c5cbcce7e58b201bc9cb630` | `69c8a76ecf25fd9e230db772436d78391db321e07488327c6fbf0afa859281bf` |
| `runtime-signed-java.synthetic` | 2 (signed) | 1144 B | `cfcef06c70d6fef87bcca84a86e0853f62a671d8285c808cd0584740839ae9f4` | `d10ca7a25c967be500f4c74cb2a4e310ac08aa786f4589bd81c25872483ce2a5` |

### Rust differential compatibility (`crates/runtime-package/src/package_golden_tests.rs`)
- Matches `packageId`, 4-space pretty `manifest.json`, `project.json`, `runtime.json`, `signature.json`, and exact ZIP entry order (`manifest.json`, `project.json`, `runtime.json`, optional `signature.json`) **byte-for-byte** against both JDK 21 golden fixtures.
- Emits ordinary single-disk ZIPs with fixed DOS timestamp `1980-01-01 00:00:00`, no ZIP64, no comments, and no extra fields; repeated builds are bit-for-bit identical in both `Deflated` and `Stored` modes.
- Every built package is self-verified through `hmi_legacy_import::package::decode_runtime_package`.
- **Remaining validation once private runtime access is available:** Generate synthetic format-2 golden packages directly with the pinned private Kotlin `RuntimePackages.build` serializer and confirm live `PackageAdmission` admission of Rust-compiled and Rust-signed packages on JVM and Android API 26.

## 3. Rust Format-2 Compiler (`crates/runtime-package`)

- **Frozen canonical schema v2 preserved:** `crates/project-model/` is unchanged (`schema/hmi-project.v2.schema.json` SHA-256 `b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`).
- **Development/simulation vs. production modes (D-004):**
  - `CompileMode::DevelopmentSimulation`: compiles `SIMULATED` packages without production approval or external connections.
  - `CompileMode::ProductionLive`: unconditionally refuses quarantined legacy-import projects (`hmistudio.importQuarantine`, `hmiforge.idMap`, `hmiforge.standardCatalog`, or `legacy-project-*` IDs) and requires at least one valid external source mapping (`LiveMappingRequired`).
  - Quarantined projects are also refused by default in `DevelopmentSimulation` unless `allow_quarantined_simulation: true` is explicitly set.
- **Supported canonical v2 subset (exact minimum legacy `schemaVersion` v1–v10):**
  - Metadata, screens, `screenOrder` (v5), absolute canvases (v1), `Row`/`Column` stacks (v2), equal-fraction root `Grid` (v3).
  - Components: `text` (`label`), `button`, `rectangle`, `ellipse`, `numericDisplay`, `indicator`, `gauge`, `progressBar`, `image`/`svgImage`, `switch`/`slider`/`numericInput`/`textInput`/`dropDown` (v10), v2 `line`/`arrow`/`polygon`, reusable `ComponentDefinition` + `FACEPLATE` (v6), passive industrial symbols (`motor`, `valve`, `conveyor`, `pump`, `tank`, `pipe`, `thermalIndicator`).
  - Tags (6 scalar types: `bool`, `int32`, `int64`, `float32`, `float64`, `string`), engineering units, S7 / OPC UA / loopback connections, guarded v9 write policies (`writeConfirmed: true`), v4 contract-1 expressions, v5/v6/v10 ordered actions, v7 single theme + verified PNG/JPEG/SVG assets, v8 security policy + screen/node permissions, v10 integer enumerations.
- **Explicit fail-closed refusal matrix:**
  - `alarms`, `recipes`, `structDataTypes`, `breakpoints`, `deviceProfiles`, `namedStyles`, `multiLocaleLocalization`, `localizedTextKey`, `themeColorToken`, `multipleThemes`, `popupScreen`, `screenLifecycleEvents`, `boxLayout`, `scrollLayout`, `wrappedRowLayout`, `wrappedColumnLayout`, `nonDefaultFlowAlignment`, `nestedGridLayout`, `asymmetricGridGaps`, `nonUniformGridTracks`, `gridCellSpan`, `asymmetricPadding`, `responsiveLayout`, `zIndex`, `aspectRatio`, `clip`, `collapsedVisibility`, `dataType` (`int8`/`int16`/`uint*`/`dateTime`/`array`/`struct`), `driverKind` (`modbusTcp`/`custom`), `connectionCredentialRef`, `writeOnlyTag`, `unpolicyWritableMapping`, `unconfirmedWritableMapping`, `containerComponent`, `bindingMemberPath`, `bindingTransform`, `writeOnlyBinding`, `valueParameterBinding`, `eventConfirmationPrompt`, `openPopupAction`, `acknowledgeAlarmsAction`, `recipeAction`, `setLocaleAction`, `missingResource`, `resourceIntegrityMismatch`, `invalidSvgResource`, and all B5-07 raster errors.

## 4. O-8 Signing Compatibility Investigation & Recommendation

### Evidence from repository records
- `docs/reuse/DEPLOYMENT_AND_PUBLISHING.md`, `docs/reuse/COMPATIBILITY_MATRIX.md`, `docs/reuse/HMIFORGE_INVENTORY.md`, and `docs/reuse/REUSE_VALIDATION_PLAN.md` document that HMI Forge `RT-01C.3a` (PR #48, merged before `92a612d`) already uses **RFC 8032 Ed25519** via **Google Tink 1.23.0** (`tink` on JVM and `tink-android` on Android, Apache-2.0).
- `runtime-android` executes 10 instrumented tests on **Android API 26 and API 34 emulators**, including shared RFC 8032 Ed25519 vectors and a pinned interop signature (`runtime/deploy/Ed25519Vectors`). Android JCA only added native Ed25519 in API 33, so Tink's pure-Java Ed25519 verifier is what guarantees Android API 26 compatibility.
- Format-2 `signature.json` carries `{"algorithm":"Ed25519","keyId":"<publisherKeyId>","value":"<standard Base64 64-byte signature>"}`.

### Recommendation
- **Adopt RFC 8032 Ed25519** in Rust using **`ed25519-dalek` `=2.2.0`** (`default-features = false, features = ["std"]`, BSD-3-Clause).
- Verified in `crates/runtime-package/src/signing_o8_tests.rs` against official RFC 8032 Section 7.1 test vectors (TV1, TV2, TV3) plus end-to-end signed format-2 package creation, archive cryptographic verification, and tamper refusal (wrong key, wrong `keyId`, bit-flipped signature, unsupported algorithm, redacted `Debug` output).

### Signed payload and remaining validation

Independent source review at pinned HMI Forge revision `92a612d104693800d7119ee4dc0114636b19002f` confirmed that `RuntimePackages.build` signs the exact final manifest bytes, with `packageId` populated. `PackageAdmission` verifies those original bytes. Rust uses the same signing input. The blank ID is used to compute the package identity.

Generate a golden fixture with the pinned private Kotlin serializer and verify Rust-signed packages on the Kotlin JVM and Android API 26 runtimes. Publisher key store migration or re-pairing is a REUSE-05 decision.

## 5. B5-07 Bounded Full Raster Decoding Closure

B5-07 required full bounded pixel decoding for imported PNG and JPEG images before rendering, extraction for use, or runtime consumption, enforcing dimension, pixel-count, and decoded-byte limits while rejecting malformed compressed data and keeping imported bytes inert until each consumer is gated.

### Shared consumer gate (`crates/legacy-import/src/raster.rs`)
- Pure-Rust decoders with `unsafe_code = "forbid"`:
  - PNG: `png = "=0.18.1"` (MIT OR Apache-2.0) with `png::Limits { bytes: limits.max_decoded_bytes }` enforced prior to decompression, full `next_frame` + terminal `finish()` verification, normalized to RGBA8.
  - JPEG: `jpeg-decoder = "=0.3.2"` (`default-features = false`, zero transitive dependencies, MIT OR Apache-2.0), strict envelope scan (`jpeg_dimensions`) + pre-decode geometry bounds + full Huffman/DQT/IDCT decompression, normalized to RGBA8.
- Default limits (`RasterLimits::DEFAULT`):
  - `max_input_bytes`: 4 MiB (`4_194_304` B)
  - `max_width` / `max_height`: `4096` px
  - `max_pixels`: `16_000_000`
  - `max_decoded_bytes`: 64 MiB (`67_108_864` B RGBA8)

### Per-consumer enforcement matrix
| Consumer boundary | Enforcement mechanism | Inertia & negative test coverage |
| --- | --- | --- |
| **Legacy import & review storage** (`crates/legacy-import`, `crates/engineering-core/src/legacy_quarantine.rs`) | Structural envelope verification supports inert evidence retention and preserves historical `0.1.0`–`0.1.5` / envelope v2–v4 replay checksums. `QuarantinedImport::payload.resources` is strictly private (no raw-byte getter). Consumers MUST call `QuarantinedImport::decode_verified_raster` / `decode_verified_raster_with_limits` (verifies SHA-256, declared `legacyWidthPx`×`legacyHeightPx`, and full bounded decoding). | `crates/legacy-import/tests/raster.rs` (3 suites: valid PNG/JPEG, dimension/pixel/decoded-byte/input/mismatch limits, corrupt zlib PNG, truncated PNG rows, illegal Huffman JPEG, corrupt DHT JPEG, invalid DQT JPEG, missing DHT JPEG, invalid scan marker, missing EOI, trailing bytes). `crates/engineering-core/tests/legacy_quarantine.rs::b5_07_raster_consumer_gate_enforces_full_decode_and_bounds`. |
| **Desktop native host & WebView IPC** (`src-tauri/src/persistence_host.rs`, `src/`) | No Tauri IPC command exposes raw imported raster bytes; `ProjectSnapshot` carries metadata + `assets/<sha256>.<ext>` paths only; UI renders no raw imported rasters. | `src-tauri/src/persistence_host.rs::native_review_keeps_imported_rasters_inert_and_b5_07_gated`. |
| **Format-2 runtime package compiler** (`crates/runtime-package/src/compiler.rs`) | Every `image/png` and `image/jpeg` resource MUST match its SHA-256 and pass `decode_bounded_raster_checked(...)` before Base64 emission into `project.json`. SVG resources must pass strict restricted SVG validation. | `crates/runtime-package/tests/compiler.rs::b5_07_compiler_refuses_corrupt_oversized_and_unverified_rasters_and_active_svg`. |

## 6. Dependency, License & CI Security Notes

- **Added dependencies (all pure Rust, permissive licenses, committed lockfiles):**
  - `crates/legacy-import`: `png = "=0.18.1"` (MIT OR Apache-2.0) + `fdeflate`/`miniz_oxide`/`adler2`/`simd-adler32` (MIT/Apache-2.0/Zlib), `jpeg-decoder = "=0.3.2"` (MIT OR Apache-2.0, 0 transitive deps).
  - `crates/runtime-package`: `ed25519-dalek = "=2.2.0"` (BSD-3-Clause) + `curve25519-dalek`/`ed25519`/`signature`/`subtle`/`zeroize` (BSD-3-Clause/MIT/Apache-2.0).
  - `src-tauri/Cargo.lock`: adds `jpeg-decoder v0.3.2` only (`png` was already in the Tauri dependency graph). Under CI-02, updating `src-tauri/Cargo.lock` triggers full desktop + MSI/DEB installer verification.
- **Advisory gate:** `.github/workflows/ci.yml` enforces `cargo audit --version 0.23.0` with zero ignored advisories on `crates/legacy-import/Cargo.lock`, `crates/engineering-core/Cargo.lock`, `crates/runtime-package/Cargo.lock`, and `src-tauri/Cargo.lock`.


## Independent P1 review corrections

The public package writers require a `CompiledProject` and refuse runtime settings that differ from the mode checked by the compiler. Both paths therefore require compiler resource validation before serialization. The raw ZIP serializers are private and exercised directly by the transport golden tests. The Ed25519 verifier uses the original entries returned by the bounded transport decoder. Caller-provided raster limits can tighten the consumer bounds.

## 7. Post-Review CI Verification, Archive vs. Entry Equality & Remaining Blockers (`2bcc3c1`)

- **Hosted CI verified on exact review-fix head `2bcc3c1eb42848e3bd548952c6c9be483b88b0aa` (18/18 checks passed):**
  - [Desktop CI run 46106604087](https://github.com/kandyman991/HMIStudio/actions/runs/46106604087): **17/17 PASS** — `changes`, `frontend`, all 6 crates on `ubuntu-24.04` and `windows-latest` (`project-model`, `engineering-core`, `legacy-import`, `runtime-package`, `hmi-engine`, `tag-engine`), zero-ignored `cargo audit` on all audited lockfiles, `desktop (ubuntu-24.04, deb)` (`5m43s`, artifact `hmi-studio-ubuntu-24.04`, 6,118,503 B), `desktop (windows-latest, msi)` (`11m53s`, artifact `hmi-studio-windows-latest`, 5,640,961 B), and `Required CI`.
  - [Engineering handoff snapshot run 46106604091](https://github.com/kandyman991/HMIStudio/actions/runs/46106604091): **1/1 PASS**.
- **Archive-level vs. entry-level byte equality (JDK 21 `ZipOutputStream` vs. Rust `zip::ZipWriter`):**
  - **Entry-level equality: 100% byte-for-byte identical.** Against `RuntimePackageFixture.java` (`runtime-unsigned-java.synthetic` and `runtime-signed-java.synthetic`), Rust emits byte-identical `manifest.json`, `project.json`, `runtime.json`, `signature.json`, `packageId`, CRC-32 checksums, uncompressed sizes, entry order, and fixed DOS timestamp `(1980, 1, 1, 0, 0, 0)`.
  - **Archive-level equality: differs at the ZIP framing layer (expected and explained).** Inspecting the raw ZIP headers shows two exact differences:
    1. *General-purpose bit flags & data descriptors:* JDK 21 `java.util.zip.ZipOutputStream` writes streaming entries with `flag_bits = 0x0808` (bit 3 `0x0008` trailing 16-byte data descriptor per entry + bit 11 `0x0800` UTF-8 flag), leaving local header CRC/sizes zeroed. Rust `zip::ZipWriter` over seekable `Cursor<Vec<u8>>` writes `flag_bits = 0x0000` (pure-ASCII entry names) with exact CRC/sizes in the local file header and no trailing data descriptors.
    2. *DEFLATE encoder implementation:* JDK 21 uses native `zlib` (`java.util.zip.Deflater`) while Rust uses `flate2` + `zlib-rs`; both produce valid RFC 1951 streams with identical uncompressed bytes and CRCs, though compressed bitstreams may differ across encoders.
  - Both formats are bit-for-bit deterministic across repeated runs within the same serializer.
- **OpenJDK 21 (`21.0.13`) cross-reader & JCA Ed25519 check (non-substitute for private Kotlin Tink admission):**
  - Compiled `crates/project-model/fixtures/valid/minimal.hmi.json` with `compile_project` + `build_signed_package` using deterministic RFC 8032 TV1 test seed (`keyId = "interop-test-key"`, `sequence = 1`, `createdAtMs = 1700000000000`, `createdBy = "hmi-studio-interop-check"`, `Deflated`):
    - `packageId`: `bb2ed9278a7e4a7265a108059d981694e67dd113b8315eeef43b03981100a381`
    - Archive size / SHA-256: `1315 B` / `c453ae8bdccd2cb28b2a38082873399883ab599c779d92453676ebc1f3469171`
    - `project.json` SHA-256: `2f38522fa44107037c38a5d49e9381c1ba4ba3d4d5663f1b46da86c9e5b9da9a`
    - `runtime.json` SHA-256: `6febe16a44ea2f76835d52722560307123be3f19ca8935a778c808fc343f0ab0`
  - Verified with OpenJDK 21 `java.util.zip.ZipFile`, `java.util.zip.ZipInputStream`, `MessageDigest("SHA-256")`, and `Signature.getInstance("Ed25519")`: entry lists and bytes match identically across streaming and random-access ZIP readers, `packageId` recomputes identically, and Ed25519 signature over the finalized `manifest.json` bytes verifies (`true`).
- **Exact blockers remaining before P1 merge (re-verified 2026-11-28):**
  1. **Private HMI Forge checkout (`92a612d104693800d7119ee4dc0114636b19002f`) unavailable in this VM:** GitHub token is scoped to `kandyman991/HMIStudio` only (`gh repo view kandyman991/hmiforge` and `kandyman991/HMIForge` return `GraphQL: Resource not accessible by integration (repository)`), and no local private checkout exists. Executing the actual private Kotlin `RuntimePackages.build` serializer and `PackageAdmission` verifier (JVM and Android) remains blocked on access to an authorized private checkout.
  2. **Android API 26 emulator unavailable in this VM:** `/opt/android-sdk` has only `platforms/android-34..36` and `build-tools/33.0.2..35.0.0`, with no `emulator/` binary, no `system-images/`, no `platforms/android-26`, and `adb devices` empty.

## 8. Verified Kotlin Golden Comparison, JVM Admission & Android API 26 Instrumentation (2026-11-28)

Both environment blockers recorded in §7 were resolved in an authorized local validation environment with the pinned private HMI Forge checkout (`92a612d104693800d7119ee4dc0114636b19002f`), OpenJDK `21.0.13.1`, Gradle `9.5.0`, and the `hmistudio-api-26` KVM-accelerated Android emulator (`ro.build.version.sdk = 26`, Android `8.0.0`, `x86_64`). All private Kotlin source and private-side test harnesses remain strictly outside this public repository; only the original public fixture emitter (`crates/runtime-package/examples/emit_interop_fixtures.rs`), Rust corrections/regression tests, and sanitized synthetic evidence are recorded here.

### Exact tested revisions
- **Rust predecessor baseline:** `bea6ec36043c88b56db725e442187155bc4641d1` (PR #40 branch `feat/reuse-04-p1-runtime-package`; corrections applied on successor commit).
- **Pinned private Kotlin runtime baseline:** `92a612d104693800d7119ee4dc0114636b19002f` (`RuntimePackages.build`, `RuntimePackages.read`, `HmiProjectJson`, `HmiProjectValidator`, `PackageAdmission`, `PackageStore`, `TrustList`, Google Tink `Ed25519Sign`/`Ed25519Verify` on JVM and `tink-android` on Android API 26).
- **Frozen canonical schema v2 preserved:** `crates/project-model/` unchanged (`schema/hmi-project.v2.schema.json` SHA-256 `b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`).

### Discrepancies discovered on `bea6ec3` and corrections applied
1. **Confirmed semantic defect (`crates/runtime-package/src/compiler.rs`):**
   - *Finding:* Rust emitted `"confirm": true` on `SETPOINT` and `MAINTAINED` write commands whenever `TagWritePolicy.confirmation_required == true`. Running the actual Kotlin `RuntimePackages.read` -> `HmiProjectValidator.validate` rejected the compiled `industrial_live_v10` package with `The project has 1 error(s), first: Setpoints are always confirmed` (`WriteRules.kt` reserves `WriteCommand.confirm` strictly for `MOMENTARY` commands).
   - *Correction:* Emit `"confirm": true` only for `CommandKind::Momentary` when `confirmation_required == true`; omit `"confirm"` for `CommandKind::Maintained` and `CommandKind::Setpoint` when `confirmation_required == true`, and fail closed (`CompileError::UnsupportedFeature("unconfirmedSetpointOrMaintained")`) if `confirmation_required == false`. Added regression test `write_command_confirm_matches_kotlin_write_rules` in `crates/runtime-package/tests/compiler.rs`.
2. **Confirmed wire formatting & metadata parity defect (`crates/runtime-package/src/package.rs`):**
   - *Finding:* Rust serialized `runtime.json` and `signature.json` as compact JSON (77 B / 197 B) instead of 4-space pretty-printed JSON (102 B / 216 B) matching Kotlin `RuntimePackages.build` (`Json { prettyPrint = true; encodeDefaults = false; ignoreUnknownKeys = false }`), and did not trim `version` or enforce Kotlin's 40-character maximum length.
   - *Correction:* Generalized `format_json_4space` in `crates/runtime-package/src/package.rs` for `manifest.json`, `runtime.json`, and `signature.json`; trimmed `version` and enforced `1..=40` UTF-16 code units. Updated `crates/runtime-package/src/package_golden_tests.rs` to verify exact 4-space Kotlin wire formatting while preserving historical `crates/legacy-import/tests/fixtures/runtime-*-java.synthetic` replay fixtures untouched.
3. **Harmless / expected differences distinguished from semantic defects:**
   - *`project.json` serialization:* Rust `compile_project` emits compact JSON omitting default fields (`501 B` for `minimal`, `2,652 B` for `industrial_live_v10`), whereas Kotlin `HmiProjectJson.encode` emits 4-space pretty-printed JSON with `encodeDefaults = true` (`1,931 B` / `5,343 B`). Deserialized `HmiProject` semantics are **100% identical** (`kotlinReloaded.project == rustDecoded.project`), `HmiProjectValidator.validate` reports **0 errors**, and because `manifest.json` hashes the actual `project.json` bytes, `runtime.json`, `manifest.json` 4-space serialization, `packageId` formula, ZIP entry order, and Tink `Ed25519Sign` vs. Rust `ed25519-dalek` `signature.json` bytes are **100% byte-for-byte identical**.
   - *ZIP archive framing:* Rust `zip::ZipWriter` (`flag_bits = 0x0000`, header CRC/sizes, `zlib-rs`) vs. JDK/Android `ZipOutputStream` (`flag_bits = 0x0808`, trailing data descriptors, native `zlib`). Entry names, order, and unpacked entry bytes match identically across both serializers and readers.

### Synthetic interop fixtures (`cargo run --locked --example emit_interop_fixtures -- <dir>`)
Deterministic public RFC 8032 test keys (non-production):
- **TV1 (trusted publisher):** `keyId = 21fe31dfa154a261626bf854046fd2271b7bed4b6abe45aa58877ef47f9721b9` (`publicKeyHex = d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a`)
- **TV2 (untrusted publisher):** `keyId = 39f713d0a644253f04529421b9f51b9b08979d08295959c4f3990ee617f5139f` (`publicKeyHex = 3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c`)

| Fixture | Format | Size | `packageId` | Archive SHA-256 |
| --- | --- | ---: | --- | --- |
| `minimal_v2_unsigned.hmipkg` | 1 | 1035 B | `1cefbb4db5f5870227a2e3cea74ad0d899a75c2ae4de25fd31a57fbf1e423f7c` | `607331a9836008db0bf976531021e73d6d15f795b5635fe60b384faea5a89680` |
| `minimal_v2_signed_seq1.hmipkg` | 2 (TV1, seq 1) | 1394 B | `932b10e150a30cde8908af2c5f34659eb0131ffe66eabcfdfa2a0dba691de9b5` | `0adfae75e0ef3f0b911b5b396bc1a48c28629697d25adda48332fd2cd1d0b26a` |
| `minimal_v2_signed_seq2.hmipkg` | 2 (TV1, seq 2) | 1393 B | `4d29b0e31c491d1094faf69ae2018add2d011e42442153281c337fa0d7519c97` | `cc0153a6ea868822934984e17206c571916665fdb5993a598dcbe057064bd93f` |
| `minimal_v2_signed_untrusted.hmipkg` | 2 (TV2, seq 3) | 1395 B | `9d94cbeeaca184f0360e68d0cae168c55d0513424cf79cccccb0d89bc0382598` | `172107b6cec7069bf08bdc08474dad1646feb5f16e5a672c85b91d602fd7bac2` |
| `industrial_live_v10_unsigned.hmipkg` | 1 | 2057 B | `4373c0183f11fcf1ab6f30f2f83cf7eb9c6a8f6f5adb637784a5f7b27f09532c` | `6bc4c041c3109e53ea97d384c4384103dc47813a3cfef0ea4ca654f5cf84e8a1` |
| `industrial_live_v10_signed_seq1.hmipkg` | 2 (TV1, seq 1) | 2411 B | `f8f069096a5919cc83558c4db5e11c257c9dbf464b467a70b776bd2dafa1ddc9` | `7f388dfd4e9f647ed92985b1e098383838da3a344b0fe6a05194d0ebf4db93d9` |
| `industrial_live_v10_signed_seq2.hmipkg` | 2 (TV1, seq 2) | 2416 B | `3f20deccec4c723bd25e9c3e81ee50314254aa1bbb9c22c5066adbd320a94c16` | `e790f1d734d0fd96ef0a23b69da3a141409524761e018e043ec356cdc8ea182a` |

### Execution evidence & test counts
- **Kotlin JVM golden & `PackageAdmission` (`:runtime:jvmTest`, private harness `Reuse04P1InteropTest` against pinned `92a612d` + Google Tink):** **3/3 PASS** (`0` failures, `0` skipped):
  - `goldenDifferentialComparisonAgainstKotlinRuntimePackagesBuild`: PASS across format-1 & format-2 `minimal` (v2, `SIMULATED`) and `industrial_live_v10` (v10, `LIVE`, S7 connection, `TagWritePolicy`, `SecurityPolicy`, `EnumerationDefinition`, B5-07 verified PNG/JPEG/SVG assets). Confirmed byte-for-byte `runtime.json`, 4-space `manifest.json`, `packageId` formula, ZIP entry order, Tink `Ed25519Sign` vs. Rust `signature.json`, and 100% identical deserialized `HmiProject` semantics.
  - `jvmPackageAdmissionAcceptsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`: PASS (unsigned `FILE`/`NETWORK` policy, pre-pairing refusal, TV1 pairing, `minimal` & `industrial_live_v10` `seq=1` & `seq=2` `Trusted` admission, `NETWORK` replay/downgrade refusal, TV2 untrusted key refusal on `FILE` and `NETWORK`).
  - `jvmPackageAdmissionRejectsAllTamperedAndMalformedRustPackages`: PASS (modified `project.json`, modified `runtime.json`, modified `manifest.json` with recomputed `packageId`, bit-flipped Ed25519 signature, mismatched `signature.json` `keyId`, legacy `ECDSA-P256-SHA256`, corrupt ZIP, empty ZIP, missing `signature.json`, path traversal entry).
- **Android API 26 instrumentation (`:runtime-android:connectedDebugAndroidTest` on `hmistudio-api-26` AVD, verified `ro.build.version.sdk = 26`, Android `8.0.0`, `x86_64`, `Android/sdk_phone_x86_64/generic_x86_64:8.0.0/OSR1.180418.004/4931640:userdebug/test-keys`, Tink Android pure-Java Ed25519):** **5/5 PASS** (`0` failures, `0` errors, `0` skipped, `1.51s`):
  - `Reuse04P1AndroidAdmissionTest`: **3/3 PASS** (`verifyRunningOnAndroidApi26`, `androidApi26AdmitsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`, `androidApi26RejectsAllTamperedAndMalformedRustPackages`).
  - `SignedPackagesOnAndroidTest`: **2/2 PASS** (`rfc8032VectorsAndTheDesktopInteropSignatureMatch`, `aSignedPackageIsAdmittedOnlyFromAPairedPublisherAndUnchanged`).
- **Rust regression checks:**
  - `crates/runtime-package`: `cargo fmt --check` PASS, `cargo clippy --locked --all-targets -- -D warnings` PASS, `cargo test --locked` **10/10 PASS** (5 unit + 5 integration).
  - `crates/legacy-import`: `tests/package.rs` **11/11 PASS**, `tests/raster.rs` **4/4 PASS**.
  - `crates/engineering-core`: `tests/legacy_quarantine.rs` **28/28 PASS**.

### Remaining limitations
- Production publisher key store, passphrase KDF, hardware-backed keystore, and device pairing remain gated on REUSE-05 and the owner O-8 decision.
- Format-3 decoding, Compose layout parity, and manual RUST-05 desktop/device acceptance belong to REUSE-04 P2.
- PR #40 remains draft with `RUST-05` reserved pending exact-head hosted CI on the corrected commit and final independent pre-merge review.

## 9. Independent Review Findings F01 & F02 Resolution (2026-11-28)

Independent review of PR #40 predecessor `f506dfdcbeec681816e1cd4dd28a06ebcd42e6eb` (18/18 hosted CI pass: Desktop CI `46129480588`, Engineering handoff snapshot `46129480577`) identified two compiler-boundary write-policy compatibility gaps between canonical schema v2 (`crates/project-model/src/validation/v2.rs`) and the pinned Kotlin runtime (`92a612d104693800d7119ee4dc0114636b19002f`, `WriteRules.kt` / `WriteCommands.kt`).

### Fail-closed compiler rules implemented (`crates/runtime-package/src/compiler.rs`)
Frozen canonical schema v2 (`crates/project-model/schema/hmi-project.v2.schema.json`, SHA-256 `b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738`) was **not modified**, and no engineering limits or pulse durations are silently clamped, rounded, or adjusted:

1. **F01 — Momentary pulse duration bounds & setpoint limit requirements:**
   - `CommandKind::Momentary`: enforces empty write limits (`unexpectedWriteLimits`), requires `pulse_ms` (`missingMomentaryPulse`), and enforces inclusive bounds `100..=5000` ms (`MIN_MOMENTARY_PULSE_MS = 100`, `MAX_MOMENTARY_PULSE_MS = 5_000`; refuses `< 100` or `> 5000` with `CompileError::UnsupportedFeature("momentaryPulseOutOfRange")`).
   - `CommandKind::Maintained`: enforces `confirmation_required == true` (`unconfirmedSetpointOrMaintained`), omits `"confirm"`, and rejects `pulse_ms` (`unexpectedPulseDuration`) and write limits (`unexpectedWriteLimits`).
   - `CommandKind::Setpoint`: enforces `confirmation_required == true` (`unconfirmedSetpointOrMaintained`), omits `"confirm"`, rejects `pulse_ms` (`unexpectedPulseDuration`), requires **both** `limits.min` and `limits.max` (`CompileError::UnsupportedFeature("missingSetpointLimits")`), enforces strict ordering `min < max` (`CompileError::UnsupportedFeature("invalidSetpointRange")`), and requires optional `step > 0` (`CompileError::UnsupportedFeature("invalidSetpointStep")`).
2. **F02 — Exact IEEE 754 binary64 representability of `INT64` setpoint limits:**
   - Because Kotlin `WriteCommand.min`, `max`, and `step` are IEEE 754 binary64 (`Double`), any canonical `INT64` limit not exactly representable in binary64 would silently round or collapse adjacent endpoints (for example `[9007199254740992, 9007199254740993]` collapsing to `[2^53, 2^53]`).
   - `is_exact_binary64_i64(v: i64) -> bool` verifies exact representability in integer arithmetic (`let mag = v.unsigned_abs(); mag == 0 || (mag >> mag.trailing_zeros()) < (1u64 << 53)`), avoiding saturating float-to-int cast edge cases (such as `i64::MAX`). Non-exact `INT64` `min`, `max`, or `step` values fail closed with `CompileError::UnsupportedFeature("inexactSetpointLimit")`. Exact values are emitted verbatim from the validated `serde_json::Number`.

### Committed source digests & Rust regression verification
- **Modified public source SHA-256 digests:**
  - `crates/runtime-package/src/compiler.rs`: `97c1512250754fe932d77f3b8dfad46956b8ddd0706237309ccc2d0bfb486803`
  - `crates/runtime-package/tests/compiler.rs`: `f689bf37bdcb6897bb81dcb05a32bc519f600bd23404af77e6a6c52e5fa1f71b`
  - `crates/runtime-package/examples/emit_interop_fixtures.rs`: `d3164b2b7bdd0c85aad855f917479471f78297a83f93fe5648ecc7d8bf36bf80`
  - `crates/project-model/schema/hmi-project.v2.schema.json`: `b7d49729750bea7a598afa89f64fa57598d5603a88d0fba0dd664abd75ab2738` (zero diff in `crates/project-model/`)
- **New Rust regression tests (`crates/runtime-package/tests/compiler.rs`):**
  - `f01_momentary_pulse_duration_boundaries_fail_closed`: confirms canonical schema v2 still accepts `1, 99, 5001, 60000` ms, compiler refuses all four with `momentaryPulseOutOfRange`, accepts exact boundaries `100` ms and `5000` ms verbatim, and round-trips both via `hmi_legacy_import::import_portable`.
  - `f01_setpoint_missing_and_equal_limits_fail_closed`: confirms canonical schema v2 still accepts missing `min`/`max` and equal `min == max` (`Int32`, `Int64`, `Float32`, `Float64`), compiler refuses missing with `missingSetpointLimits` and equal with `invalidSetpointRange`, and strictly ordered limits without `step` compile verbatim.
  - `f02_int64_setpoint_exact_binary64_representability`: confirms canonical schema v2 still accepts lossy `INT64` limits (`[2^53, 2^53+1]`, `-(2^53+1)`, `2^53+3`, `i64::MAX`, `i64::MIN+1`, `i64::MAX-1022`, and lossy `step = 2^53+1`), compiler refuses all seven with `inexactSetpointLimit`, and exact binary64 `INT64` ranges (`[-2^53, 2^53]` step `1`, `[2^53, 2^53+2]` step `2`, `[i64::MIN, i64::MAX-1023]` step `1024`) compile verbatim.
- **Local verification passed:**
  - `crates/runtime-package`: `cargo fmt --check` PASS, `cargo clippy --all-targets --locked -- -D warnings` PASS, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` PASS, `cargo test --locked` **13/13 PASS** (5 unit + 8 integration).
  - `crates/legacy-import`: `tests/package.rs` **11/11 PASS**, `tests/raster.rs` **4/4 PASS**.
  - `crates/engineering-core`: `tests/legacy_quarantine.rs` **28/28 PASS**.

### Preserved interoperability evidence & boundary fixture for Legion execution
- **Prior §8 evidence preserved unchanged:** Running `emit_interop_fixtures` produces **100% byte-for-byte identical** archives, `packageId`s, and SHA-256 digests for all 7 default fixtures (`minimal_v2_*` and `industrial_live_v10_*`) validated on `f506dfd` (Kotlin JVM 3/3 PASS, Android API 26 5/5 PASS).
- **Optional boundary fixture (`cargo run --manifest-path crates/runtime-package/Cargo.toml --locked --example emit_interop_fixtures -- <dir> --f01-f02-boundaries`):**
  - `f01_f02_boundaries_v10_signed_seq1.hmipkg` (format 2, TV1, seq 1, OPC UA `LIVE`, containing `pulseMs = 100`, `pulseMs = 5000`, `Int64` setpoint `[-9007199254740992, 9007199254740994]` `step = 2`, and `Float64` setpoint `[-12.5, 12.5]` `step = 0.5`):
    - Size: `1846 B`
    - `packageId`: `8cf7abe0c24f1026712ca31b05ed2fee078450ebad3fd2ea28860e688a410ef9`
    - Archive SHA-256: `30ec7b88efbc95fb781812509cc2978e8586a4b82cc6f1459b5b1c78a1a1e843`
    - `manifest.json` SHA-256: `1559feecf45c0964e64bb42b8eddfdc1f830503104fe829a6a004243230e98b9`
    - `signature.json` SHA-256: `2bf60ce54f2f376bcd5818859d40a0422aab078c2512f2df8ff0952fcff21f52`
- **Completed Legion JVM & Android API 26 differential validation (2026-11-29):**
  - **Tested revisions:** Rust PR #40 head `de5010ef68b94e3d15c202d4933a53010d82a7e1` vs. pinned private HMI Forge `92a612d104693800d7119ee4dc0114636b19002f` on OpenJDK `21.0.13.1`, Gradle `9.5.0`, and `hmistudio-api-26` emulator (`ro.build.version.sdk=26`, `Build.VERSION.SDK_INT=26`, Android `8.0.0`, `x86_64`). Private harness code remains strictly in the private checkout outside this public repository.
  - **Fixture verified identical on both platforms:** `f01_f02_boundaries_v10_signed_seq1.hmipkg` (`1846 B`, archive SHA-256 `30ec7b88efbc95fb781812509cc2978e8586a4b82cc6f1459b5b1c78a1a1e843`, admitted `packageId = 8cf7abe0c24f1026712ca31b05ed2fee078450ebad3fd2ea28860e688a410ef9`).
  - **Kotlin JVM (`:runtime:jvmTest`, `Reuse04P1InteropTest`):** **4 passed, 0 failed, 0 skipped** — `goldenDifferentialComparisonAgainstKotlinRuntimePackagesBuild`, `jvmPackageAdmissionAcceptsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`, `jvmPackageAdmissionRejectsAllTamperedAndMalformedRustPackages`, `jvmAdmitsAndDecodesF01F02WritePolicyBoundaries`.
  - **Android API 26 (`:runtime-android:connectedDebugAndroidTest`, `Reuse04P1AndroidAdmissionTest` on `hmistudio-api-26`, SDK 26):** **4 passed, 0 failed, 0 skipped** — `verifyRunningOnAndroidApi26`, `androidApi26AdmitsValidRustSignedPackagesAndEnforcesSequenceAndPolicy`, `androidApi26RejectsAllTamperedAndMalformedRustPackages`, `androidApi26AdmitsAndDecodesF01F02WritePolicyBoundaries`.
  - **Decoded Kotlin `WriteCommand` values asserted on both platforms** (using real `RuntimePackages.read`, `HmiProjectValidator.validate`, fresh test store, trusted synthetic TV1 publisher, and real `PackageAdmission` -> `PackageStore.Installed.Ok`):
    - `tag-pulse-min`: `CommandKind.MOMENTARY`, `pulseMs=100` (`effectivePulseMs=100`), `confirm=false`
    - `tag-pulse-max`: `CommandKind.MOMENTARY`, `pulseMs=5000` (`effectivePulseMs=5000`), `confirm=true`
    - `tag-sp-i64`: `CommandKind.SETPOINT`, `min=-9007199254740992` (`-9.007199254740992E15`), `max=9007199254740994` (`9.007199254740994E15`), `step=2` (`2.0`)
    - `tag-sp-f64`: `CommandKind.SETPOINT`, `min=-12.5`, `max=12.5`, `step=0.5`

## 10. REUSE-04 P2 — First Working Format-3 Canonical Decoder Slice (2026-11-29)

REUSE-04 P1 merged to `main` via PR #40 at `0b05bd99c0eb112f200c87d64e08c57ead8615db`. This section records the **first REUSE-04 P2 slice**: a deterministic Rust format-3 canonical package writer (`crates/runtime-package`) paired with an explicit format-3 decoder in the private Kotlin runtime, proven end-to-end on JVM and Android API 26 with format-2 regressions green. Private Kotlin source and private test harnesses remain strictly in the private repository.

### Format-3 Wire Contract (First Slice)
- **Archive & integrity:** Identical single-disk ordinary ZIP rules, limits (`MAX_PACKAGE_BYTES = 64 MiB`, `MAX_ENTRY_BYTES = 48 MiB`, `MAX_ENTRIES = 8`), fixed DOS timestamp `1980-01-01 00:00:00`, canonical entry order (`manifest.json`, `project.json`, `runtime.json`, optional `signature.json`), SHA-256 file checksums, and `packageId` formula (`SHA-256` of 4-space `manifest.json` with blank `packageId`).
- **Format & schema dispatch:** `manifest.format = 3`, `manifest.schemaVersion = 2`. `project.json` carries frozen canonical schema-v2 JSON (`format = "hmi-studio.project"`, `schemaVersion = 2`, max node depth `32`, unique screen/node IDs). Unsupported package formats (e.g. `4`) and incompatible canonical schema versions (e.g. `1`, `3`) fail closed.
- **Signing & dev/simulation policy:** Signed format-3 packages carry `sequence > 0`, `publisherKeyId`, and `signature.json` (Ed25519 over exact finalized `manifest.json` bytes) and pass through `PackageAdmission` + sequence anti-downgrade identically to format 2. Unsigned format-3 packages carry no signing fields and preserve the existing D-004 development/simulation policy (refused on `NETWORK`; allowed on `FILE` only when `allowUntrustedFiles = true`). Format 1 and format 2 remain fully supported.

### Deterministic Format-3 Fixtures (`emit_interop_fixtures --format3-nested`)
Synthetic frozen schema-v2 project `prj-p2-nested` (`"Nested Layout P2"`, screen `scr-overview` `"Line 1 Overview"`, root `Column` `n-root` -> children `[n-title (text), n-toolbar (Row -> [n-status (indicator), n-start-btn (button)]), n-footer (text)]`):
| Fixture | Format | Size | `packageId` | Archive SHA-256 |
| --- | --- | ---: | --- | --- |
| `format3_nested_v2_signed_seq1.hmipkg` | 3 (TV1, seq 1, `SIMULATED`) | 1892 B | `d31b525786144389934829b4659c3412191b6ef45602921f48ab90de8aad28e0` | `8f2e50cac912a49014cc5a322d89564c1f3e311c49cdc09a39db044dc093aebf` |
| `format3_nested_v2_unsigned.hmipkg` | 3 (unsigned, `SIMULATED`) | 1534 B | `5e77e53ea3db7e3d5ee317d24ace0420c9a2dfc2c41a2c80dcaa733351ee1de0` | `9cfdc33c143612a3967914ef20c5df2e79a43824d4e2f23561c3c302325215a9` |

### Verified Cross-Platform Results
- **Tested revisions:** HMIStudio `main` base `0b05bd99c0eb112f200c87d64e08c57ead8615db` (P2 branch `feat/reuse-04-p2-format3-decoder`); private runtime development base `b812bf85d86df7edfa89b335cd00e87efe52a8e0` (P1 baseline was `92a612d`), private format-3 draft PR #58 head `97b5888ad5dcf07795edca0f32f422009bac0cd6`; OpenJDK `21.0.13.1`, Gradle `9.5.0`, `hmistudio-api-26` emulator (`ro.build.version.sdk = 26`, `Build.VERSION.SDK_INT = 26`, Android `8.0.0`, `x86_64`).
- **Rust (`crates/runtime-package`):** `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`, `cargo test --locked` **15 passed, 0 failed, 0 skipped** (5 unit + 8 `compiler` + 2 `format3`).
- **Kotlin JVM:**
  - `:core:jvmTest`: **245 passed, 0 failed, 0 skipped** (including format-1/2 `RuntimePackagesTest` 5/5 and `SignedPackagesTest` 5/5).
  - `:runtime:jvmTest`: **48 passed, 0 failed, 0 skipped** (including `Format3PackageDecoderTest` 4/4: `jvmAdmitsAndDecodesFormat3NestedLayoutPackage`, `jvmRefusesUnsupportedPackageFormatVersion`, `jvmRefusesIncompatibleCanonicalSchemaVersion`, `jvmRefusesMalformedAndIntegrityFailingFormat3Payload`; plus `SignedPackageTrustTest` 15/15).
- **Android API 26 (`:runtime-android:connectedDebugAndroidTest` on `hmistudio-api-26`, SDK 26):** **4 passed, 0 failed, 0 skipped** (`Format3AndroidDecoderTest` 2/2: `androidApi26AdmitsAndDecodesFormat3NestedLayoutPackage`, `androidApi26RefusesUnsupportedFormatIncompatibleSchemaAndMalformedPayload`; `SignedPackagesOnAndroidTest` 2/2: `rfc8032VectorsAndTheDesktopInteropSignatureMatch`, `aSignedPackageIsAdmittedOnlyFromAPairedPublisherAndUnchanged`).

### Unsupported in This First P2 Decoder Slice (Subsequent Work)
- Compose `hmi-ui` semantic layout rendering parity and visual/bounds comparison against Tauri preview.
- Canonical layout elements beyond `column`/`row`/`box`/`absolute`/`component` (`grid`, `scroll`, `instance`).
- Format-3 `LIVE` mode (external connections, tag mappings, write policies), bindings, expressions, actions, themes, embedded assets, localization keys, and manual RUST-05 acceptance.

The format-3 writers reject quarantined input by default. A host may explicitly opt in for an isolated simulation export using the signed or unsigned writer with quarantine opt-in. LIVE format-3 export remains unsupported. The decoder refuses an unsupported component kind or a present non-object node layout or properties field with a node-specific diagnostic.

### Final Interoperability Verification on Corrected Heads (`b3f8141` / `cc3a53a`, 2026-11-29)
- **Tested revisions:** HMIStudio PR #41 `b3f81418ebc2720b414d0c1f1a1dd57bbb5d3d92` vs. private HMI Forge PR #58 `cc3a53af8d1531cdcb363422ee46796be0f45189` (3/3 hosted + Android emulator CI checks passed).
- **Regenerated fixture SHA-256 (byte-identical across Rust, JVM, and Android API 26):** `format3_nested_v2_signed_seq1.hmipkg` = `8f2e50cac912a49014cc5a322d89564c1f3e311c49cdc09a39db044dc093aebf` (`packageId = d31b525786144389934829b4659c3412191b6ef45602921f48ab90de8aad28e0`); `format3_nested_v2_unsigned.hmipkg` = `9cfdc33c143612a3967914ef20c5df2e79a43824d4e2f23561c3c302325215a9`.
- **Rust (`crates/runtime-package`):** **16 passed, 0 failed, 0 skipped** (5 unit + 8 `compiler` + 3 `format3`, including `format3_quarantine_requires_explicit_simulation_consent_for_both_writers`).
- **Kotlin JVM:** `:core:jvmTest` **245 passed, 0 failed, 0 skipped** (`RuntimePackagesTest` 5/5, `SignedPackagesTest` 5/5); `:runtime:jvmTest` **49 passed, 0 failed, 0 skipped** (`Format3PackageDecoderTest` 5/5 incl. `refusesUnsupportedKindAndMalformedNodeFields`, `SignedPackageTrustTest` 15/15).
- **Android API 26 (`hmistudio-api-26`, `ro.build.version.sdk = 26`):** **5 passed, 0 failed, 0 skipped** (`Format3AndroidDecoderTest` 3/3 incl. `refusesUnsupportedKindAndMalformedNodeFields`, `SignedPackagesOnAndroidTest` 2/2).

## 11. REUSE-04 P2 Phase 2 — Compose Semantic Layout Rendering Parity (2026-11-29)

Phase 1 format-3 decoder PRs merged to `main`: `HMIForge #58` at `0ed63462a6951962b05b6ddd9435bd073687f233` and `HMIStudio #41` at `2ea51c8a30d3ffb9df7277ba41e3b8b7a8656fb5`. This slice delivers semantic layout rendering equivalence between the engineering preview (`src/layout-preview.ts`) and the private Kotlin/Compose runtime (`CanonicalScreenView` in `hmi-ui`, Compose-only without Canvas) using frozen canonical schema v2 as the single authoritative contract.

### Parity Fixtures (`emit_interop_fixtures --format3-parity`)
| Fixture | Coverage | Archive SHA-256 |
| --- | --- | --- |
| `format3_parity_nested_flow.hmipkg` | Nested `Column`/`Row`, `padding`, `spacing`, `spaceBetween`, `weight`, `fill(0.5)`, `crossAlign`, `visibility: hidden` & `collapsed`, `text`/`button`/`indicator`/`rectangle` | `6f2cefd709295af463a8959b67fec9a37304e2660a0dbe36611fb20885af5cb9` |
| `format3_parity_box_absolute.hmipkg` | `Box` (`contentAlignment: center`, `padding`, `clip: true`), nested `Absolute` `(x, y)` positioning, `zIndex`, clipped overflow child, `ellipse`/`numericDisplay`/`rectangle` | `044023d8a87638c4b7e82afc5444f137697b6e1350b6671e90fea84ee334e27e` |
| `format3_parity_responsive.hmipkg` | `fill` root `Column` + weighted `Row` (`weight` 2:1, `minWidth: 80`, `maxWidth: 260`, `fill(0.5)` `crossAlign: center`, `gauge`) across `800×480`, `1280×720`, `480×320` | `719792c1018491a32e4feceed0da5bd94486837627c207e42c7064f12d8fdb34` |

### Differential Layout Comparison Results (`tolerance <= 1.0 dp`)
Geometric parity (`x`, `y`, `width`, `height`, and clipped overflow bounds) is compared directly between `computePreviewBounds` (`src/layout-preview.ts`) and real Compose `getBoundsInRoot()` on JVM (`Density(1f)`) and Android API 26 (`hmistudio-api-26`, SDK 26), cleanly separated from platform-dependent font glyph metrics. During verification, the `1280×720` differential test caught and fixed a real Compose weighted-`maxWidth` constraint defect (`Modifier.weight(..., fill = true)` bypassed `widthIn(max = 260.dp)` at `372.0 dp` vs `260.0 dp`; resolved with `fill = false` + `widthIn`/`heightIn` + `fillMaxWidth`/`fillMaxHeight`).

| Fixture & Viewport | Nodes | JVM max delta | Android API 26 max delta | Status |
| --- | ---: | ---: | ---: | --- |
| `format3_parity_nested_flow` @ `800×480` | 11 (+1 collapsed excluded) | `0.0 dp` | `0.0 dp` | PASS (`<= 1.0 dp`) |
| `format3_parity_box_absolute` @ `600×400` | 7 (incl. clipped overflow) | `0.0 dp` | `0.0 dp` | PASS (`<= 1.0 dp`) |
| `format3_parity_responsive` @ `800×480` | 8 | `0.0 dp` | — | PASS (`<= 1.0 dp`) |
| `format3_parity_responsive` @ `1280×720` | 8 | `0.0 dp` | — | PASS (`<= 1.0 dp`) |
| `format3_parity_responsive` @ `480×320` | 8 | `0.667 dp` | `0.667 dp` | PASS (`<= 1.0 dp`) |

### Verified Test Suites (Private Draft PR #59 `703571c91f84a928ea7cb37ca0ccd7bb63d2ca40`)
- **Rust (`crates/runtime-package`):** `cargo fmt --check`, strict Clippy `-D warnings`, `cargo test --locked` **16/16 PASS**.
- **Frontend (`src/layout-preview.ts`, `tests/layout-preview.test.mjs`):** `tsc --noEmit` PASS; **10/10 PASS**.
- **Kotlin JVM:** `:core:jvmTest` **245/245 PASS**, `:hmi-ui:jvmTest` **8/8 PASS** (`CanonicalLayoutParityTest` 6/6 incl. malformed/unsupported refusal suite + `HoldButtonTest` 2/2), `:runtime:jvmTest` **49/49 PASS** (`Format3PackageDecoderTest` 5/5 + `SignedPackageTrustTest` 15/15).
- **Android API 26 (`hmistudio-api-26`, SDK 26):** **8/8 PASS** (`CanonicalLayoutParityAndroidTest` 3/3 + `Format3AndroidDecoderTest` 3/3 + `SignedPackagesOnAndroidTest` 2/2).

### Remaining Limitations (Subsequent Slices)
- `grid`, `scroll`, `instance`, and wrapped `row`/`column` (`wrap = true`) fail closed with actionable diagnostics.
- Format-3 `LIVE` connections, tags and write policies, bindings, expressions, actions, themes, assets, localization keys and manual RUST-05 acceptance remain open.

The engineering preview's Box alignment is covered by a browser regression using the signed Box/Absolute fixture above. With Vite running, execute `python3 tests/box-preview-dom.py tests/fixtures/format3_parity_box_absolute.hmipkg` in an environment with Playwright and Chromium. The test supplies the project through the desktop snapshot bridge and measures the rendered DOM at the current zoom. In root-relative logical units, the 80×80 badge starts at (260, 160), the absolute layer at (150, 100), and the overflow child has a visible area of 60×30. The paired runtime tests open the same signed archive using the device admission policy and render the active screen through RuntimeRoot.

### Signing dependency correction (2026-11-29)

The PR #42 baseline at `970dfaf` pinned `ed25519-dalek 2.2.0` and locked `curve25519-dalek 4.1.3`. RUSTSEC-2026-0620 requires 5.1.0 or later on the patched release line. The package now pins stable `ed25519-dalek 3.0.0` with the `zeroize` feature and locks `curve25519-dalek 5.1.0`. Package verification calls `verify_strict` on the original manifest bytes.

Cargo audit 0.23.0 reported one vulnerability on the baseline and zero on the corrected runtime-package lockfile. All 16 locked package tests and all-target Clippy passed. Running the same emitter with `--f01-f02-boundaries --format3-nested --format3-parity` on both revisions produced identical bytes and package IDs for all 13 archives. All archive digests match the entries above, including the signed Box archive used by the runtime tests.

## 12. REUSE-04 P2 Phase 3 — Runtime Semantic Integration & Milestone Completion Preparation (2026-11-29)

Phase 2 Compose layout parity PRs merged to `main` after cross-repository acceptance checks: `kandyman991/hmiforge#59` at `4defb4a9d7f46ae5f35c984fdac6195f28bda316` and `kandyman991/HMIStudio#42` at `2e782b979bf5941ed0145677cc37c9b89b3014d9`. The `RUST-05` reservation moved to `feat/reuse-04-p2-runtime-semantics`.

### Scope Delivered (Phase 3A–E)
- **A. Industrial runtime semantics:** `build_canonical_signed_package_with_resources` supports format-3 `LIVE` mode (unconditionally refusing quarantined projects, requiring valid external connection + mapped tag, and enforcing F01/F02 write policy bounds). The private Kotlin runtime (`kandyman991/hmiforge#60`, head `0f507c7e4f84f31f3aee602d2553cd003cfc63ef`) decodes canonical `connections`, typed `tags`, and `v2.industrial` (`ConnectionPolicy`, `TagWritePolicy`, `SecurityPolicy`, screen/node permissions) directly into existing `HmiProject` / `LiveData` / `WriteController` / `OperatorAccess` / `AccessRules` / `RuntimeController` abstractions with zero parallel runtime architectures.
- **B. Expressions & operator interactions:** Bounded, deterministic `CanonicalExpressionEvaluator` propagates `Quality.UNCERTAIN` and `Quality.BAD` fail-closed on stale tags, connection loss, or division by zero. Canonical `events`/`actions` (`navigate`, `back`, `openPopup`, `closePopup`, `writeTag`, `toggleTag`, `stepTag`) and `locks` route through `RuntimeController` and `RuntimeRoot`.
- **C. Presentation semantics:** Format-3 packages carry B5-07-verified embedded resources under `assets/<resource-id>` (listed in `manifest.files` with SHA-256 + byte size and covered by the Ed25519 manifest signature; max 28 assets, `MAX_ENTRIES = 32` for format 3 while format 1 and 2 remain strictly restricted to `manifest.json`, `project.json`, `runtime.json`, and optional `signature.json`). `CanonicalScreenView` renders `ProjectTheme` tokens, verified PNG/JPEG/SVG `ProjectAsset`s via Compose-native `AssetImage`, and live `CanonicalLocalization` (`textKey`) language switching (`RuntimeController.selectLocale`).
- **D. Remaining layout semantics (Compose-native, zero `Canvas`):** Extended both `src/layout-preview.ts` (`nodeStyle`, `previewLimit`, `computePreviewBounds`) and `CanonicalScreenView` (`hmi-ui`) with `Grid` (fixed/fraction/auto tracks, `columnGap`/`rowGap`, `gridCell` spans), `Scroll` (`vertical`/`horizontal`/`both`), `Instance` (depth-bounded `ComponentDefinition` expansion), and wrapped `Row`/`Column` (`wrap = true`).

### Phase 3 Deterministic Fixtures (`emit_interop_fixtures --format3-phase3`)
All 13 prior fixtures remain byte-identical. Two new signed format-3 fixtures cover Phase 3A–E:

| Fixture | Format | Size | `packageId` | Archive SHA-256 |
| --- | --- | ---: | --- | --- |
| `format3_phase3_industrial_live.hmipkg` | 3 (TV1, seq 1, `LIVE`, B5-07 PNG `assets/res-logo`) | 2929 B | `57bc413995b5809ff73b551481a005e38dfcf1fff8de0e3d4c37924e34fc443a` | `dcce92c6c4f3f37d81493c335eb13a329e33b3d9fe056e2655ac516080100782` |
| `format3_phase3_layouts_full.hmipkg` | 3 (TV1, seq 1, `SIMULATED`, `Grid`/`Instance`/`Row(wrap)`/`Scroll`) | 1966 B | `1094db0bdc019690d425944340e1b8298a58e6a2d6514e11e2546b3e2db24bd0` | `19b38813c23c7950fcd0779016c48d8bd0fc95ab97b3beef268ab4fe2434d1fc` |

### Verified Cross-Platform Test Results
- **Rust (`crates/runtime-package`):** `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`, `cargo test --locked` **17 passed, 0 failed, 0 skipped** (5 unit + 8 `compiler` + 4 `format3` incl. `format3_live_with_b5_07_assets_and_write_policy_fail_closed`).
- **Frontend (`src/layout-preview.ts`, `tests/layout-preview.test.mjs`):** `npx tsc --noEmit` PASS; **11 passed, 0 failed, 0 skipped** (incl. `Grid`, `Scroll`, `Instance`, wrapped `Row`/`Column`, and fail-closed refusal cases).
- **Kotlin JVM (`kandyman991/hmiforge#60`, `0f507c7e`):**
  - `:core:jvmTest`: **245 passed, 0 failed, 0 skipped** (format-1/2 regressions green).
  - `:hmi-ui:jvmTest`: **9 passed, 0 failed, 0 skipped** (incl. `CanonicalPhase3LayoutParityTest` verifying all 13 boxes of `format3_phase3_layouts_full.hmipkg` within `<= 1.0 dp`; zero `Canvas(` calls in `CanonicalScreenRenderer.kt`).
  - `:runtime:jvmTest`: **54 passed, 0 failed, 0 skipped** (incl. `CanonicalPhase3E2eRuntimeTest`: signed `LIVE` admission, industrial mappings + Momentary/Maintained/Setpoint write policies, SecurityModel, dark theme, B5-07 PNG asset, live `en` -> `de` localization switch, screen navigation `scr-main` -> `scr-detail` -> `scr-main`, unauthorized write refusal, expression evaluation with `UNCERTAIN`/`BAD`/div-by-zero propagation, tampered asset refusal, untrusted signature refusal).
- **Android API 26 (`:runtime-android:connectedDebugAndroidTest` on `hmistudio-api-26`, `ro.build.version.sdk = 26`):** **19 executed: 13 passed, 0 failed, 6 skipped** (incl. `CanonicalPhase3AndroidE2eTest` **2/2 PASS** covering `LIVE` admission, B5-07 PNG asset, `en` -> `de` switching, screen navigation, and `Grid`/`Instance`/wrapped `Row`/`Scroll` parity `<= 1.0 dp`; the 6 skipped cases are native engine-binary tests that skip when no native engine binary is bundled in the debug APK).

### Phase 3 Final Validation & Milestone Closure Preparation (2026-11-30)

#### Focused F01–F09 Verification & Consumer Defect Resolution
All F01–F09 implementation boundaries were audited against live runtime execution (rather than mock existence alone):
- **F01 (Bounded raster & SVG safety):** Bounded PNG/JPEG pixel decoding (`4 MiB` encoded cap, `4096x4096`, `16M` pixels, `64 MiB` RGBA8) and `SvgSanitizer` execute at both admission and render consumer boundaries, rejecting truncated/corrupt compressed payloads, oversized dimensions, and active SVG elements.
- **F02 (Format-3 integrity & fixture preservation):** Ed25519 manifest signing, ZIP archive bounds (`8 MiB` archive and uncompressed total, `<= 32` entries), and negative asset checks (missing/extra/duplicate/tampered bytes) are verified fail-closed, with all **15** deterministic fixture `packageId`s and archive SHA-256 digests unchanged and format-1/2 import boundaries preserved.
- **F03 (Fail-closed industrial writes & commissioning):** Read-only tag refusal, unknown/duplicate connection & tag refusal, exact IEEE 754 binary64 representability for `INT64` setpoint limits, momentary pulse bounds (`100..=5000 ms`), mandatory confirmation on maintained/setpoint writes, and simulator commissioning isolation are enforced fail-closed at both compiler and runtime consumers.
- **F04 (Second-precision session expiry):** Exact `autoLogoutSeconds` (`1..=4_294_967_295`) expiration runs across tick and every write/action boundary, cancelling in-flight confirmations and disarming live control upon logout or expiry.
- **F05 (Real engine integration):** Real native `hmi-engine` execution against isolated synthetic loopback and local OPC UA test servers verifies authorized writes, unauthorized/unarmed refusals, connection drop & process crash disarming, and clean reconnect without stale arming.
- **F06 (Operator events, confirmation & popup routing):** Consumer audit uncovered two F06 edge cases in the paired runtime PR (#60) and resolved both with regression coverage: (1) canonical popup screens were not forwarding component events through the controller confirmation pipeline, and (2) components declaring both `click` and `press` shared one execution list rather than keeping each event's declared actions and permission checks isolated, while duplicate canonical event names on a single component are now rejected at decode time.
- **F07 (Component instances & parameter binding):** Cycle detection, depth (`<= 16`) and expanded-node (`<= 1024`) budgets, scoped hierarchical IDs, and inherited permissions execute fail-closed. Consumer audit also fixed parameter-bound caption rendering on buttons and indicators when evaluated before a live tag snapshot arrives (preserving `---` fail-closed display on `Quality.BAD`).
- **F08 (Real Chromium DOM vs Compose parity):** Headless Chromium workspace DOM boxes match Compose JVM and Android API 26/34 bounds within `<= 1.0 dp` (all 13 Phase 3 layout nodes verified).
- **F09 (Expressions, transforms, themes, localization, gauges & refusals):** Value transforms (`Linear`, `Invert`, `Bit`, `Map`), Compose `ImageVector` graphical gauges (zero `Canvas`), theme tokens, live `en`/`de` switching, fail-closed `UNCERTAIN`/`BAD`/div-by-zero propagation, and strict unsupported-feature refusals are verified.

#### Individual Explanation of Previously Skipped Android Tests & 20/20 Execution
Earlier local runs of the Android instrumented suite reported **6 skipped** cases. Individual inspection confirmed every skip was an intentional `Assume` environment guard rather than incomplete functionality:
1. **`EngineOnAndroidTest` native engine startup (`no engine in this build`):** Requires the `x86_64` `libhmiengine.so` binary built and packaged into the APK JNI directory.
2. **`EngineOnAndroidTest` loopback live values (`no engine in this build`):** Same bundled native engine binary prerequisite.
3. **`EngineOnAndroidTest` OPC UA live values over network:** Requires both bundled `libhmiengine.so` and host test-server `opcuaEndpoint` / `opcuaNamespace` instrumentation arguments.
4. **`LiveRuntimeOnAndroidTest` armed momentary loopback command (`no engine in this build`):** Requires bundled `libhmiengine.so`.
5. **`LiveRuntimeOnAndroidTest` on-screen live conveyor setup, arming & operation (`no engine in this build`):** Requires bundled `libhmiengine.so`.
6. **`LiveRuntimeOnAndroidTest` OPC UA network setpoint write:** Requires both bundled `libhmiengine.so` and host test-server instrumentation arguments.

With `x86_64` native engine packaging enabled and the isolated host OPC UA test server active, **all applicable Android suites ran with 0 skips**:
- **Android API 26 (`hmistudio-api-26`):** **20 passed, 0 failed, 0 skipped** across all 8 instrumented suites + dedicated device-owner `KioskOnAndroidTest` (`deviceOwner=true`) **1/1 PASS**.
- **Android API 34 (`hmistudio-api-34`):** **20 passed, 0 failed, 0 skipped** across all 8 instrumented suites + dedicated device-owner `KioskOnAndroidTest` (`deviceOwner=true`) **1/1 PASS**.

#### Cumulative Legion Validation Matrix (2026-11-30)

| Suite / Check | Scope & Conditions | Result |
| --- | --- | --- |
| `HMIStudio` `crates/engineering-core` | `fmt`, `clippy -D warnings`, `rustdoc`, `cargo test --locked` | **92 passed, 0 failed, 0 ignored** |
| `HMIStudio` `crates/project-model` | `fmt`, `clippy -D warnings`, `rustdoc`, `cargo test --locked`, `validate` example | **104 passed, 0 failed, 0 ignored** |
| `HMIStudio` `crates/tag-engine` | `fmt`, `clippy -D warnings`, `rustdoc`, `cargo test --locked` | **89 passed, 0 failed, 2 pre-existing ignored** |
| `HMIStudio` `crates/legacy-import` | `fmt`, `clippy -D warnings`, `rustdoc`, `cargo test --locked` | **89 passed, 0 failed, 0 ignored** |
| `HMIStudio` `crates/runtime-package` | `fmt`, `clippy -D warnings`, `rustdoc`, `cargo test --locked` | **18 passed, 0 failed, 0 ignored** |
| `HMIStudio` `crates/hmi-engine` | `fmt`, `clippy --features test-server`, `rustdoc`, `cargo test --locked --features test-server -- --test-threads=1` | **81 passed, 0 failed, 0 ignored** |
| `HMIStudio` `src-tauri` | `cargo fmt --check` (local `cargo test` skipped due to absent `libglib2.0-dev`; verified on hosted CI) | `fmt` PASS; full build/test on CI |
| `HMIStudio` `cargo-audit` 0.23.0 | All 5 lockfiles (`engineering-core`, `legacy-import`, `runtime-package`, `hmi-engine`, `src-tauri`) | **0 vulnerabilities** |
| `HMIStudio` CI, notices & roadmap | `.github/ci` unittests, `check_engine_notices.py`, `roadmap.test.mjs` | **32/32 CI**, **220 deps**, **10/10 roadmap** |
| `HMIStudio` Frontend & Chromium DOM | `tsc --noEmit`, `vite build`, Node tests, headless Chromium `phase3-layout-dom.mjs` | **25/25 Node tests**, **13/13 DOM nodes** |
| Deterministic interop fixtures | `emit_interop_fixtures --f01-f02-boundaries --format3-nested --format3-parity --format3-phase3` | **15/15 byte-identical** |
| Paired runtime (`kandyman991/hmiforge#60`) engine | `fmt`, `clippy --features test-server`, `cargo test --features test-server` | **37/37 across 10 suites, 0 failed** (note: 2 pre-existing untouched advisories remain in the runtime repo's separate engine lockfile, outside Phase 3 scope; `HMIStudio/crates/hmi-engine/Cargo.lock` has 0) |
| Paired runtime JVM & Desktop | Full Gradle verification with real `hmi-engine`, OPC UA & S7 test servers | **516 passed, 0 failed, 0 skipped** (core 245, hmi-ui 9, storage 27, tag-import 5, engine-client 13, studio-desktop 143, runtime 63, runtime-desktop 11) |
| Paired runtime Android API 26 & 34 | Bundled `x86_64` engine + host OPC UA server + `deviceOwner=true` kiosk check | **API 26: 20/20 + 1/1 PASS**; **API 34: 20/20 + 1/1 PASS** (**0 skipped**) |

### O-11 Evaluation — Generated Kotlin Export (Requirement Retained)
Under milestone criterion **O-11**, generated Kotlin/Compose source export was evaluated against the completed format-3 canonical runtime architecture:
- **Finding:** Format-3 `.hmipkg` packages now execute canonical schema-v2 screens, layouts (`Column`, `Row`, `Box`, `Absolute`, `Grid`, `Scroll`, `Instance`, wrapping), live/simulated bindings, expressions, operator interactions, access control, themes, localization, and B5-07 assets directly inside the existing Compose Multiplatform runtime on JVM and Android API 26+ without code generation.
- **Disposition:** The O-11 requirement is **retained, not removed**. Generated Kotlin export is not required for runtime execution of canonical projects, but remains an explicit owner-controlled requirement for static/offline/auditable Kotlin source export.
- **Remaining O-11 Implementation Scope (if built rather than deferred):**
  1. Deterministic Kotlin/Compose source emitter translating validated schema-v2 screens, layouts, themes, localization tables, verified B5-07 assets, expressions, write policies, and access rules into reviewable multiplatform Kotlin source.
  2. Automated build verification and differential visual/behavioral parity suite (`<= 1.0 dp`, identical write/security refusals) comparing generated code against data-driven format-3 execution on JVM and Android.
  3. Export packaging UI/CLI integration in `HMIStudio` preserving quarantine and commissioning gates.
- **Roadmap Placement:** Tracked at the **REUSE-04** O-11 evaluation gate and paired with **RUST-05** criterion *"Evaluate REUSE-03/04 mapping and generated Kotlin/Compose separately"*. Before closing `REUSE-04`, the owner must either (a) authorize implementing generated Kotlin export prior to formal acceptance, or (b) record explicit owner deferral of static export implementation to a tracked follow-up milestone (independent of or alongside `REUSE-05`–`REUSE-06`).

### Remaining Prerequisites for REUSE-04 Acceptance & REUSE-05 Authorization
1. **Final independent review & merge of Phase 3 PRs:** Complete review and merge of `kandyman991/HMIStudio#43` and `kandyman991/hmiforge#60` on verified green exact-head CI.
2. **Owner manual acceptance sign-off (`RUST-05`):** Execute and sign off the Windows & Android Manual Acceptance Procedure below (Windows installer generation remains gated on explicit owner authorization).
3. **Owner O-11 disposition:** Record formal owner approval either scheduling generated Kotlin export implementation before milestone closure or explicitly deferring it to a tracked follow-up milestone.
4. **Milestone transition & `REUSE-05` preflight:** Transition `REUSE-04` to `accepted` only after (1)–(3) complete; only then release `RUST-05` / authorize `REUSE-05` (`RUST-07`, Deployment Modes A and B) after confirming deployment listener protocol, O-8, and signing decisions.

### Executable Windows & Android Manual Acceptance Procedure (RUST-05)
Each step marks what is already **Automated (Verified)** versus what requires **Owner Manual Check (Required)** prior to milestone closure:

1. **Project Creation, Editing, Saving & Reopening**
   - *Automated (Verified):* Schema v2 validation (`project-model` 104/104), workspace/designer command tests (`25/25`).
   - *Owner Manual Check (Required — Windows HMIStudio):* Launch HMIStudio on Windows, create a new canonical schema-v2 project, add screens/components/tags/connections, save to disk, close and reopen the project, and confirm lossless restoration of screens, tags, write policies, themes, localization strings, and assets.
2. **Nested & Responsive Layouts**
   - *Automated (Verified):* Real headless Chromium DOM (`13/13` nodes) vs JVM & Android API 26/34 Compose parity (`<= 1.0 dp` delta) across `Column`, `Row(wrap)`, `Box`, `Absolute`, `Grid`, `Scroll`, and nested `Instance`.
   - *Owner Manual Check (Required — Windows & Android):* Resize the Windows designer viewport and Windows desktop runtime window (e.g. `480x320`, `600x400`, `1280x720`), and rotate/inspect an Android API 26+ device/emulator; confirm zero unintended clipping, overlap, or misaligned `Grid`/`Scroll`/`Instance`/wrapped rows.
3. **Runtime Package Generation & Signing**
   - *Automated (Verified):* Rust `runtime-package` (`18/18`), 15/15 byte-identical Ed25519-signed `.hmipkg` fixtures, B5-07 asset & format-1/2 boundary checks.
   - *Owner Manual Check (Required — Windows HMIStudio; blocked on desktop integration):* The format-3 writer is a library in this slice. **Runtime → Export** is still planned, so the current Windows editor cannot export the package. Until the writer is available through the desktop, the deterministic fixtures can exercise runtime admission but cannot satisfy this desktop export check. Once the editor path is implemented, verify a signed LIVE export with mapped tags and verified assets, its archive SHA-256 and package ID, and the quarantine refusal.
4. **Runtime Installation & Project Admission**
   - *Automated (Verified):* Cross-repository signed admission, sequence monotonicity, trusted-key verification, and tamper refusal on JVM and Android API 26/34.
   - *Owner Manual Check (Required — Windows & Android):* Install the Windows runtime (only after explicit owner authorization for installer generation) and Android APK on target devices; pair/enroll the publisher public key in the runtime trust store, admit the signed format-3 `.hmipkg`, and confirm replay (stale sequence), corrupted asset bytes, and untrusted signatures are rejected fail-closed.
5. **Simulation Without Production Approval**
   - *Automated (Verified):* Isolated loopback driver execution & simulator commissioning guard (`commissioningAllowed` refused for simulator drivers in package JSON).
   - *Owner Manual Check (Required — Windows & Android):* Load a `SIMULATED` / isolated `loopback` package on Windows desktop and Android runtimes without production commissioning credentials; verify operator screens run and simulate tag updates cleanly while physical field drivers remain blocked unless explicitly commissioned.
6. **Industrial Communication Against Isolated Simulated Endpoints**
   - *Automated (Verified):* Real native `hmi-engine` E2E tests against isolated loopback and OPC UA / S7 test servers on JVM and Android API 26/34 (`EngineOnAndroidTest`, `LiveRuntimeOnAndroidTest`).
   - *Owner Manual Check (Required — Windows & Android):* Connect Windows and Android runtimes to an isolated local test server (OPC UA / Modbus TCP / S7 simulator — never live plant equipment), verify live tag polling, quality badges, and setpoint write round-trips reflected on the test server.
7. **Operator Controls, Permissions & Write Confirmation**
   - *Automated (Verified):* `click`/`press`/`release`/`longPress`, isolated `click` vs `press` handlers, popup event routing, navigation, viewer/logged-out write refusals, confirmation prompts, and exact `autoLogoutSeconds` expiry cancellation.
   - *Owner Manual Check (Required — Windows & Android):* Exercise screen navigation (`Main` -> `Detail` -> `Back`) and popups; confirm writes are blocked when logged out or in viewer role; log in as operator, arm live control, test Momentary (`press`/`release`), Maintained, and Setpoint confirmation dialogs (confirming both Proceed and Cancel), and verify inactivity timeout disarms live control and cancels any open confirmation prompt.
8. **Themes, Images & Localization**
   - *Automated (Verified):* `BoundedRasterDecoder`, `SvgSanitizer`, light/dark theme tokens, Compose `ImageVector` gauges, and live `en`/`de` text/key resolution on JVM and Android.
   - *Owner Manual Check (Required — Windows & Android):* Toggle light/dark theme (if configured), inspect crisp rendering of embedded PNG/JPEG/SVG graphics and graphical gauges, switch runtime locale (`en` <-> `de`), and confirm all bound labels and confirmation dialogs update immediately.
9. **Failure Handling & Recovery**
   - *Automated (Verified):* Connection drop & engine crash disarming, `Quality.BAD` `---` fail-closed display, div-by-zero expression handling, clean reconnect without restoring arming, and Device-Owner kiosk mode (`KioskOnAndroidTest` on API 26 & 34).
   - *Owner Manual Check (Required — Windows & Android):* Stop the isolated test server during an armed session, verify immediate disarm, explicit degraded/bad indicators (`---`), and refusal of writes; restart the server, verify telemetry resumes while live arming stays safely off until re-armed; on Android verify kiosk pinning behavior on hardware/emulator.

### Independent Review Findings F01–F09 Resolution (2026-11-29)
Integrated ChatGPT's corrective baselines (`HMIStudio` `c52b75df`, `HMIForge` `e57a3aa6`) and completed all nine independent review findings across `HMIStudio` PR #43 and private `kandyman991/hmiforge#60` (`68efe8248ef6036b92755d786d3821f4e7b60495`):
- **F01 (Bounded raster decoding & SVG sanitization):** Full B5-07 consumer validation (`<= 4 MiB` compressed, `<= 4096×4096`, `<= 16M` pixels, `<= 64 MiB` RGBA8, full compressed-stream decode) implemented via `BoundedRasterDecoder` (JVM `ImageIO` + Android `BitmapFactory` + strict PNG CRC/chunk & JPEG SOI/EOI framing) and `SvgSanitizer.validateAndSanitize` at both admission and render boundaries; signed format-3 packages with truncated PNG, corrupt JPEG, 4097×1 PNG bomb, or active `<script>` SVG fail closed on JVM and Android API 26.
- **F02 (Package verification):** Verified bounded format-3 transport path (`decode_runtime_package_for_verification`) and signed writer structural self-check while preserving format-1/2-only legacy import admission. Added negative Rust tests (`format3_verifier_refuses_missing_extra_duplicate_and_tampered_assets`) for missing, extra, duplicate, and tampered assets plus tampered signatures. Regenerated all 15 deterministic fixtures: all 15 archive SHA-256 digests and `packageId`s remain byte-identical.
- **F03 (Write-policy validation):** Enforced independent consumer-side validation of exact INT64 binary64 representability, typed values, momentary pulse range (`100..=5000 ms`), mandatory confirmations, setpoint bounds/steps, duplicate/unknown references, read-only tag write-policy refusal, and physical `commissioningAllowed` refusal on test drivers (`loopback`/`simulator`).
- **F04 (Automatic logout):** Enforced exact canonical `autoLogoutSeconds` without rounding to minutes; verified sub-minute `30 s` expiry, activity touch reset, live-control disarm + pending confirmation cancellation on expiry, post-expiry command refusal, and format-1/2 `autoLogoutMinutes` preservation.
- **F05 (Real industrial communication validation):** Validated end-to-end against the real `hmi-engine` binary and isolated synthetic loopback endpoint: signed format-3 `LIVE` admission → `RuntimeController` → operator authentication → live control arming → authorized Momentary (200 ms pulse + read-back), Maintained (event + WriteController confirmation + read-back), Setpoint (`[-12.5, 12.5]` step `0.5`, out-of-range refusal + `7.5` read-back), unauthorized/unarmed refusals, engine crash/disconnect disarm + reconnect without restoring arming, explicit disarm, and intact audit chain.
- **F06 (Operator interaction semantics):** Implemented full `click`, `press`, `release`, `longPress` pointer lifecycle and localized event-level `confirm` dialogs with mandatory re-authorization (session expiry, screen identity, permissions, live write authorization) after confirmation and before execution; tested cancellation, screen change, logout/expiry, and denied permissions.
- **F07 (Component instances):** Implemented parameter resolution (`tagParameter`, `parameter`, defaults, pass-through nested parameters), instance-scoped IDs (`inst/child`), independent multi-instance tag routing, inherited node permissions, direct/indirect cycle rejection, depth limit (`16`), and total expanded node budget (`1024`).
- **F08 (Actual layout parity):** Extended `src/main.tsx` (`Preview`) and `src/layout-preview.ts` (`scrollbarWidth: "none"` on `scroll` containers, caught by real DOM measurement of `345 px` vs `360 px` classic scrollbar gutter) and added `tests/phase3-layout-dom.mjs` driving headless Chromium against the production Vite bundle. All 13 measured Chromium DOM boxes (`Grid`, `Instance`, wrapped `Row`, clipped `Scroll`) match real Compose `getBoundsInRoot()` on JVM (`:hmi-ui:jvmTest`) and Android API 26 (`hmistudio-api-26`) within `<= 1.0 dp` (`0.0 dp` max delta).
- **F09 (Silent semantic degradation & graphical gauge):** Implemented `Linear`/`Invert`/`Bit`/`Map` value transforms, genuine Compose-native graphical `gauge` (`ImageVector` dial + linear scale bar, zero `Canvas`), and explicit fail-closed refusals for unsupported data types, `member` bindings, `responsive` overrides, named `style`, invalid theme hex colors, and unsupported events.
- **Cumulative local validation:** Rust `legacy-import` **89/89 PASS**, `runtime-package` **18/18 PASS** (`fmt --check`, `clippy -D warnings`, `rustdoc -D warnings`); Frontend `tsc --noEmit` PASS, **11/11 PASS**, Vite build + real Chromium DOM **13/13 nodes PASS**; Kotlin JVM `:core:jvmTest` **245/245**, `:hmi-ui:jvmTest` **9/9**, `:runtime:jvmTest` (with real `hmi-engine`) **61/61**; Android API 26 (`hmistudio-api-26`, SDK 26) **20 executed: 14 PASS, 0 FAIL, 6 SKIP** (`CanonicalPhase3AndroidE2eTest` **3/3 PASS**). Both PR #43 and private PR #60 remain open in draft for final independent review; REUSE-04 remains `in_progress`.
