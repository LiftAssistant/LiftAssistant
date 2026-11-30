#[allow(dead_code)]
#[path = "../examples/support/pl2303_usbfs_artifact.rs"]
mod pl2303_usbfs_artifact;

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../examples/support/pl2303_usbfs.rs"]
mod pl2303_usbfs;

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../examples/support/pl2303_usbfs_field_runner.rs"]
mod pl2303_usbfs_field_runner;

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use pl2303_usbfs_artifact::{
    FIELD_ACQUISITION_LAYER, FIELD_ARTIFACT_FORMAT_VERSION, FIELD_ARTIFACT_ORIGIN,
    FIELD_ARTIFACT_PURPOSE, FIELD_SOFTWARE_RX_ONLY_ASSURANCE, FinalizedPl2303FieldCapture,
    FinalizedPl2303OffElevatorCapture, HISTORICAL_9600_8N1_PROFILE, InspectedPl2303Artifact,
    MAX_SERIALIZED_BYTES, MAX_TRANSFER_ERROR_BYTES, OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION,
    OFF_ELEVATOR_ARTIFACT_PURPOSE, OFF_ELEVATOR_CONTEXT, PL2303_BCD_DEVICE, PL2303_BULK_IN,
    PL2303_INTERFACE, PL2303_LINE_9600_8N1, PL2303_PID, PL2303_VID, Pl2303CaptureEndReason,
    Pl2303CaptureOutcome, Pl2303ConfigurationTopology, Pl2303DeviceDescriptor,
    Pl2303FieldCaptureBody, Pl2303OffElevatorCaptureBody, Pl2303RxEntry, UNPROVEN, UNPROVEN_FALSE,
    USBFS_FD_ACCESS_VALUE, parse_and_verify_artifact, read_and_verify_artifact_file,
    sanitize_transfer_error, sha256_hex, validate_pl2303gt_topology,
};

static TEST_PATH_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn unique_test_path(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "liftassistant-pl2303-{label}-{}-{}",
        std::process::id(),
        TEST_PATH_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ))
}

fn valid_device_descriptor_bytes() -> [u8; 18] {
    [
        18,
        1,
        0x00,
        0x02, // USB 2.00
        0x00,
        0x00,
        0x00,
        64,
        (PL2303_VID & 0xff) as u8,
        (PL2303_VID >> 8) as u8,
        (PL2303_PID & 0xff) as u8,
        (PL2303_PID >> 8) as u8,
        (PL2303_BCD_DEVICE & 0xff) as u8,
        (PL2303_BCD_DEVICE >> 8) as u8,
        1,
        2,
        3,
        1, // bNumConfigurations = 1
    ]
}

fn valid_configuration_descriptor_bytes() -> Vec<u8> {
    vec![
        9, 2, 39, 0, 1, 1, 0, 0xa0, 50, // configuration
        9, 4, 0, 0, 3, 0xff, 0, 0, 0, // interface 0
        7, 5, 0x81, 3, 10, 0, 1, // interrupt IN
        7, 5, 0x02, 2, 64, 0, 0, // bulk OUT (unused)
        7, 5, 0x83, 2, 64, 0, 0, // bulk IN (RX)
    ]
}

fn sample_field_body(entries: Vec<Pl2303RxEntry>) -> Pl2303FieldCaptureBody {
    let raw_bytes: usize = entries.iter().map(|entry| entry.bytes.len()).sum();
    let end_reason = Pl2303CaptureEndReason::DurationElapsed;
    Pl2303FieldCaptureBody {
        acquisition_layer: FIELD_ACQUISITION_LAYER.to_owned(),
        application_protocol_tx_requested: false,
        assurance_acknowledgement: FIELD_SOFTWARE_RX_ONLY_ASSURANCE.to_owned(),
        auto_discovery: false,
        baud_scan: false,
        break_requested: false,
        bulk_in_endpoint: PL2303_BULK_IN,
        configuration_topology: Pl2303ConfigurationTopology::expected(),
        descriptor: Pl2303DeviceDescriptor::from_raw(&valid_device_descriptor_bytes()).unwrap(),
        device_reset_requested: false,
        end_reason,
        ended_at_micros: 3_000_000,
        endpoint_reset_requested: false,
        entries,
        flow_control_write_requested: false,
        format_version: FIELD_ARTIFACT_FORMAT_VERSION,
        hxn_flow_control_none_verified: true,
        interface_number: PL2303_INTERFACE,
        kernel_usb_stack_side_effect_free: UNPROVEN_FALSE.to_owned(),
        line_coding_verified_9600_8n1: true,
        line_coding_write_requested: false,
        modem_control_requested: false,
        observed_hxn_flow_control_register_0a: 0xff,
        observed_line_coding: PL2303_LINE_9600_8N1,
        origin: FIELD_ARTIFACT_ORIGIN.to_owned(),
        outcome: Pl2303CaptureOutcome::derive(raw_bytes, end_reason),
        physical_passivity: UNPROVEN_FALSE.to_owned(),
        purpose: FIELD_ARTIFACT_PURPOSE.to_owned(),
        raw_bytes,
        real_lce_compatibility: UNPROVEN.to_owned(),
        requested_duration_seconds: 3,
        requested_profile: HISTORICAL_9600_8N1_PROFILE.to_owned(),
        requested_usb_node: "/dev/bus/usb/001/002".to_owned(),
        serial_payload_tx_requested: false,
        session_id: "r3a-pl2303-field-00112233445566778899aabbccddeeff".to_owned(),
        software_rx_only: true,
        transfer_error: None,
        unlock_or_terminal_navigation: false,
        usb_bulk_out_endpoint_used: false,
        usb_control_out_requested: false,
        usbfs_fd_access: USBFS_FD_ACCESS_VALUE.to_owned(),
    }
}

#[test]
fn canonical_field_and_off_elevator_serialization_match_sorted_key_json() {
    let field_body = sample_field_body(vec![Pl2303RxEntry {
        bytes: b"LIFTASSISTANT_SYNTHETIC\r\n".to_vec(),
        observed_at_micros: 120_000,
    }]);
    let struct_bytes = serde_json::to_vec(&field_body).unwrap();
    let value_bytes = serde_json::to_vec(&serde_json::to_value(&field_body).unwrap()).unwrap();
    assert_eq!(struct_bytes, value_bytes);

    let off_elevator_body = Pl2303OffElevatorCaptureBody {
        application_protocol_tx_requested: false,
        auto_discovery: false,
        baud_scan: false,
        break_requested: false,
        bulk_in_endpoint: PL2303_BULK_IN,
        configuration_topology: Pl2303ConfigurationTopology::expected(),
        context_acknowledgement: OFF_ELEVATOR_CONTEXT.to_owned(),
        descriptor: Pl2303DeviceDescriptor::from_raw(&valid_device_descriptor_bytes()).unwrap(),
        device_reset_requested: false,
        end_reason: Pl2303CaptureEndReason::DurationElapsed,
        ended_at_micros: 3_000_000,
        endpoint_reset_requested: false,
        entries: Vec::new(),
        flow_control_write_requested: false,
        format_version: OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION,
        hxn_flow_control_none_verified: true,
        hxn_flow_control_register_0a: 0xff,
        interface_number: PL2303_INTERFACE,
        line_coding_after: PL2303_LINE_9600_8N1,
        line_coding_before: PL2303_LINE_9600_8N1,
        modem_control_requested: false,
        physical_passivity: UNPROVEN_FALSE.to_owned(),
        purpose: OFF_ELEVATOR_ARTIFACT_PURPOSE.to_owned(),
        raw_bytes: 0,
        real_controller_use_authorized: false,
        real_lce_compatibility: UNPROVEN.to_owned(),
        requested_duration_seconds: 3,
        requested_profile: HISTORICAL_9600_8N1_PROFILE.to_owned(),
        requested_usb_node: "/dev/bus/usb/001/002".to_owned(),
        serial_payload_tx_requested: false,
        session_id: "r3a-pl2303-usb-00112233445566778899aabbccddeeff".to_owned(),
        transfer_error: None,
        unlock_or_terminal_navigation: false,
        usb_bulk_out_endpoint_used: false,
        usb_control_out_adapter_configuration_requested: false,
        usb_control_out_operations: Vec::new(),
        usbfs_fd_access: USBFS_FD_ACCESS_VALUE.to_owned(),
    };
    let off_struct = serde_json::to_vec(&off_elevator_body).unwrap();
    let off_value = serde_json::to_vec(&serde_json::to_value(&off_elevator_body).unwrap()).unwrap();
    assert_eq!(off_struct, off_value);
}

#[test]
fn offline_inspector_verifies_valid_field_and_off_elevator_artifacts_and_rejects_mutation() {
    let silent = FinalizedPl2303FieldCapture::finalize(sample_field_body(Vec::new())).unwrap();
    let encoded = silent.to_json_bytes().unwrap();

    let path = unique_test_path("inspect-field-silent");
    fs::write(&path, &encoded).unwrap();
    let inspected = read_and_verify_artifact_file(&path).unwrap();
    fs::remove_file(&path).unwrap();

    match &inspected {
        InspectedPl2303Artifact::Field(parsed) => {
            assert_eq!(parsed, &silent);
            assert_eq!(parsed.body().origin, FIELD_ARTIFACT_ORIGIN);
            assert_eq!(parsed.body().purpose, FIELD_ARTIFACT_PURPOSE);
            assert_eq!(parsed.body().outcome, Pl2303CaptureOutcome::PassiveSilent);
        }
        InspectedPl2303Artifact::OffElevator(_) => panic!("expected field artifact"),
    }

    let report = inspected.format_inspection_report();
    for expected in [
        "integrity_sha256_verified: true",
        "origin: FIELD_EVIDENCE_CANDIDATE",
        "purpose: ANDROID_USBFS_SOFTWARE_RX_ONLY_FIELD_CAPTURE",
        "usb_identity: 067b:23c3 bcdDevice=0305",
        "line_coding_write_requested: false",
        "usb_control_out_requested: false",
        "flow_control_write_requested: false",
        "serial_payload_tx_requested: false",
        "usb_bulk_out_endpoint_used: false",
        "modem_control_requested: false",
        "break_requested: false",
        "device_reset_requested: false",
        "endpoint_reset_requested: false",
        "kernel_usb_stack_side_effect_free: false/unproven",
        "physical_passivity: false/unproven",
        "real_lce_compatibility: unproven",
        "raw_bytes: 0",
        "end_reason: DURATION_ELAPSED",
        "outcome: PASSIVE_SILENT",
    ] {
        assert!(
            report.contains(expected),
            "missing {expected:?} in:\n{report}"
        );
    }
    assert!(!report.contains("CPU561_VALIDATED"));

    // Mutating any field without recomputing sha256 fails integrity verification first,
    // even when the mutation also breaks a semantic invariant like raw_bytes or flow control.
    let mut tampered: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    tampered["capture"]["observed_hxn_flow_control_register_0a"] = serde_json::json!(0x1c);
    let err = parse_and_verify_artifact(&serde_json::to_vec(&tampered).unwrap())
        .unwrap_err()
        .to_string();
    assert!(err.contains("SHA-256"), "unexpected error: {err}");

    let mut tampered_invariant: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    tampered_invariant["capture"]["raw_bytes"] = serde_json::json!(1);
    let err = parse_and_verify_artifact(&serde_json::to_vec(&tampered_invariant).unwrap())
        .unwrap_err()
        .to_string();
    assert!(err.contains("SHA-256"), "unexpected error: {err}");

    // Even with a recomputed SHA-256, violating field safety flags or outcome fails closed.
    let mut forged: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    forged["capture"]["line_coding_write_requested"] = serde_json::json!(true);
    forged["sha256"] =
        serde_json::json!(sha256_hex(&serde_json::to_vec(&forged["capture"]).unwrap()));
    assert!(parse_and_verify_artifact(&serde_json::to_vec(&forged).unwrap()).is_err());

    let mut forged_outcome: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    forged_outcome["capture"]["end_reason"] = serde_json::json!("DEVICE_DISCONNECTED");
    forged_outcome["capture"]["ended_at_micros"] = serde_json::json!(500_000);
    forged_outcome["capture"]["outcome"] = serde_json::json!("PASSIVE_SILENT");
    forged_outcome["sha256"] = serde_json::json!(sha256_hex(
        &serde_json::to_vec(&forged_outcome["capture"]).unwrap()
    ));
    assert!(parse_and_verify_artifact(&serde_json::to_vec(&forged_outcome).unwrap()).is_err());

    let mut forged_passive_claim: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    forged_passive_claim["capture"]["physical_passivity"] = serde_json::json!("true");
    forged_passive_claim["sha256"] = serde_json::json!(sha256_hex(
        &serde_json::to_vec(&forged_passive_claim["capture"]).unwrap()
    ));
    assert!(
        parse_and_verify_artifact(&serde_json::to_vec(&forged_passive_claim).unwrap()).is_err()
    );

    // Extra unknown field fails closed.
    let mut extra_field: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
    extra_field["capture"]["cpu561_validated"] = serde_json::json!(true);
    extra_field["sha256"] = serde_json::json!(sha256_hex(
        &serde_json::to_vec(&extra_field["capture"]).unwrap()
    ));
    assert!(parse_and_verify_artifact(&serde_json::to_vec(&extra_field).unwrap()).is_err());

    // Off-elevator artifact (matching the 2026-11-25 executed run) also verifies cleanly.
    let off_capture = serde_json::json!({
        "format_version": 1,
        "purpose": OFF_ELEVATOR_ARTIFACT_PURPOSE,
        "context_acknowledgement": OFF_ELEVATOR_CONTEXT,
        "session_id": "r3a-pl2303-usb-00112233445566778899aabbccddeeff",
        "requested_usb_node": "/dev/bus/usb/001/002",
        "requested_profile": HISTORICAL_9600_8N1_PROFILE,
        "requested_duration_seconds": 3,
        "descriptor": Pl2303DeviceDescriptor::from_raw(&valid_device_descriptor_bytes()).unwrap(),
        "configuration_topology": Pl2303ConfigurationTopology::expected(),
        "interface_number": 0,
        "bulk_in_endpoint": 0x83,
        "usbfs_fd_access": USBFS_FD_ACCESS_VALUE,
        "application_protocol_tx_requested": false,
        "serial_payload_tx_requested": false,
        "usb_control_out_adapter_configuration_requested": false,
        "usb_control_out_operations": [],
        "usb_bulk_out_endpoint_used": false,
        "modem_control_requested": false,
        "break_requested": false,
        "device_reset_requested": false,
        "endpoint_reset_requested": false,
        "flow_control_write_requested": false,
        "auto_discovery": false,
        "baud_scan": false,
        "unlock_or_terminal_navigation": false,
        "physical_passivity": UNPROVEN_FALSE,
        "real_lce_compatibility": UNPROVEN,
        "real_controller_use_authorized": false,
        "line_coding_before": PL2303_LINE_9600_8N1,
        "line_coding_after": PL2303_LINE_9600_8N1,
        "hxn_flow_control_register_0a": 0xff,
        "hxn_flow_control_none_verified": true,
        "entries": [],
        "raw_bytes": 0,
        "ended_at_micros": 3_000_000,
        "end_reason": "DURATION_ELAPSED",
        "transfer_error": null,
    });
    let off_envelope = serde_json::json!({
        "capture": off_capture,
        "sha256": sha256_hex(&serde_json::to_vec(&off_capture).unwrap()),
    });
    let inspected_off =
        parse_and_verify_artifact(&serde_json::to_vec(&off_envelope).unwrap()).unwrap();
    assert!(matches!(
        inspected_off,
        InspectedPl2303Artifact::OffElevator(_)
    ));
    let off_report = inspected_off.format_inspection_report();
    assert!(off_report.contains("purpose: OFF_ELEVATOR_ADAPTER_PLATFORM_VALIDATION"));
    assert!(off_report.contains("line_coding_write_requested: false"));
    assert!(off_report.contains("derived_outcome: PASSIVE_SILENT"));

    // Off-elevator artifact WITH conditional SET_LINE_CODING also finalizes and verifies cleanly,
    // while inconsistent usb_control_out_operations fails closed.
    let mut off_reconfigured = off_capture.clone();
    off_reconfigured["line_coding_before"] = serde_json::json!([0x00, 0xc2, 0x01, 0, 0, 0, 8]);
    off_reconfigured["usb_control_out_adapter_configuration_requested"] = serde_json::json!(true);
    off_reconfigured["usb_control_out_operations"] =
        serde_json::json!(["SET_LINE_CODING_9600_8N1"]);
    let off_reconfig_body: Pl2303OffElevatorCaptureBody =
        serde_json::from_value(off_reconfigured.clone()).unwrap();
    let finalized_off = FinalizedPl2303OffElevatorCapture::finalize(off_reconfig_body).unwrap();
    let inspected_reconfig =
        parse_and_verify_artifact(&finalized_off.to_json_bytes().unwrap()).unwrap();
    let reconfig_report = inspected_reconfig.format_inspection_report();
    assert!(reconfig_report.contains("line_coding_write_requested: true"));
    assert!(reconfig_report.contains("SET_LINE_CODING_9600_8N1"));

    let mut bad_off_ops = off_reconfigured;
    bad_off_ops["usb_control_out_operations"] = serde_json::json!(["SET_CONTROL_LINE_STATE"]);
    let bad_off_env = serde_json::json!({
        "capture": bad_off_ops,
        "sha256": sha256_hex(&serde_json::to_vec(&bad_off_ops).unwrap()),
    });
    assert!(parse_and_verify_artifact(&serde_json::to_vec(&bad_off_env).unwrap()).is_err());
}

#[test]
fn artifact_parser_rejects_oversized_duplicate_key_and_structural_bound_violations() {
    let oversized = vec![b' '; MAX_SERIALIZED_BYTES + 1];
    assert!(parse_and_verify_artifact(&oversized).is_err());

    let silent = FinalizedPl2303FieldCapture::finalize(sample_field_body(Vec::new())).unwrap();
    let text = String::from_utf8(silent.to_json_bytes().unwrap()).unwrap();
    let dup = text.replacen("\"raw_bytes\":0", "\"raw_bytes\":0,\"raw_bytes\":0", 1);
    assert!(parse_and_verify_artifact(dup.as_bytes()).is_err());

    let resign = |mut body: serde_json::Value| -> Vec<u8> {
        let digest = sha256_hex(&serde_json::to_vec(&body).unwrap());
        serde_json::to_vec(&serde_json::json!({
            "capture": body.take(),
            "sha256": digest,
        }))
        .unwrap()
    };

    let base_value = serde_json::to_value(silent.body()).unwrap();

    // Empty entry rejected.
    let mut empty_entry = base_value.clone();
    empty_entry["entries"] = serde_json::json!([{"bytes": [], "observed_at_micros": 1}]);
    assert!(parse_and_verify_artifact(&resign(empty_entry)).is_err());

    // Entry > 64 bytes rejected.
    let mut big_entry = base_value.clone();
    big_entry["entries"] = serde_json::json!([{"bytes": vec![1u8; 65], "observed_at_micros": 1}]);
    big_entry["raw_bytes"] = serde_json::json!(65);
    big_entry["outcome"] = serde_json::json!("BYTES_CAPTURED");
    assert!(parse_and_verify_artifact(&resign(big_entry)).is_err());

    // Non-monotonic timestamps rejected.
    let mut non_mono = base_value.clone();
    non_mono["entries"] = serde_json::json!([
        {"bytes": [0x41], "observed_at_micros": 500},
        {"bytes": [0x42], "observed_at_micros": 400},
    ]);
    non_mono["raw_bytes"] = serde_json::json!(2);
    non_mono["outcome"] = serde_json::json!("BYTES_CAPTURED");
    assert!(parse_and_verify_artifact(&resign(non_mono)).is_err());

    // DURATION_ELAPSED with mismatched ended_at_micros rejected.
    let mut bad_end = base_value.clone();
    bad_end["ended_at_micros"] = serde_json::json!(2_999_999);
    assert!(parse_and_verify_artifact(&resign(bad_end)).is_err());

    // ENTRY_LIMIT with fewer than MAX_ENTRIES rejected.
    let mut fake_limit = base_value.clone();
    fake_limit["end_reason"] = serde_json::json!("ENTRY_LIMIT");
    fake_limit["outcome"] = serde_json::json!("ENDED_WITHOUT_PAYLOAD");
    assert!(parse_and_verify_artifact(&resign(fake_limit)).is_err());

    // Mismatched raw_bytes vs entries sum rejected.
    let mut bad_sum = base_value.clone();
    bad_sum["raw_bytes"] = serde_json::json!(1);
    bad_sum["outcome"] = serde_json::json!("BYTES_CAPTURED");
    assert!(parse_and_verify_artifact(&resign(bad_sum)).is_err());

    // Forged AGGREGATE_BYTE_LIMIT with zero bytes rejected.
    let mut forged_agg = base_value.clone();
    forged_agg["end_reason"] = serde_json::json!("AGGREGATE_BYTE_LIMIT");
    forged_agg["ended_at_micros"] = serde_json::json!(1000);
    forged_agg["outcome"] = serde_json::json!("ENDED_WITHOUT_PAYLOAD");
    assert!(parse_and_verify_artifact(&resign(forged_agg)).is_err());

    // Control characters in session_id rejected (prevents report line injection).
    let mut injected_sid = base_value.clone();
    injected_sid["session_id"] = serde_json::json!("sid\nSPOOFED_LINE: true");
    assert!(parse_and_verify_artifact(&resign(injected_sid)).is_err());

    // Control characters or oversized transfer_error rejected.
    let mut injected_err = base_value.clone();
    injected_err["end_reason"] = serde_json::json!("TRANSFER_ERROR");
    injected_err["ended_at_micros"] = serde_json::json!(1000);
    injected_err["outcome"] = serde_json::json!("ENDED_WITHOUT_PAYLOAD");
    injected_err["transfer_error"] = serde_json::json!("io error\nSPOOFED: true");
    assert!(parse_and_verify_artifact(&resign(injected_err)).is_err());

    let mut oversized_err = base_value;
    oversized_err["end_reason"] = serde_json::json!("TRANSFER_ERROR");
    oversized_err["ended_at_micros"] = serde_json::json!(1000);
    oversized_err["outcome"] = serde_json::json!("ENDED_WITHOUT_PAYLOAD");
    oversized_err["transfer_error"] = serde_json::json!("x".repeat(MAX_TRANSFER_ERROR_BYTES + 1));
    assert!(parse_and_verify_artifact(&resign(oversized_err)).is_err());

    // sanitize_transfer_error bounds length and removes control characters cleanly.
    let sanitized = sanitize_transfer_error(&format!("err\nline2\t{}", "a".repeat(600)));
    assert!(sanitized.len() <= MAX_TRANSFER_ERROR_BYTES);
    assert!(!sanitized.chars().any(char::is_control));
    assert_eq!(
        sanitize_transfer_error("  \n\r\t "),
        "USB bulk IN transfer error"
    );

    // Offline inspector refuses non-regular inputs (directories and character devices) before open.
    let dir_err = read_and_verify_artifact_file(&std::env::temp_dir())
        .unwrap_err()
        .to_string();
    assert!(
        dir_err.contains("regular file"),
        "unexpected error: {dir_err}"
    );
    #[cfg(target_os = "linux")]
    {
        let dev_err = read_and_verify_artifact_file(std::path::Path::new("/dev/null"))
            .unwrap_err()
            .to_string();
        assert!(
            dev_err.contains("regular file"),
            "unexpected error: {dev_err}"
        );
    }
}

#[test]
fn topology_validator_accepts_exact_pl2303gt_and_rejects_drift() {
    let cfg = valid_configuration_descriptor_bytes();
    let parsed = validate_pl2303gt_topology(&cfg).unwrap();
    assert_eq!(parsed, Pl2303ConfigurationTopology::expected());

    let mut wrong_ep = cfg.clone();
    wrong_ep[34] = 0x84;
    assert!(validate_pl2303gt_topology(&wrong_ep).is_err());

    let mut wrong_class = cfg.clone();
    wrong_class[14] = 0x02;
    assert!(validate_pl2303gt_topology(&wrong_class).is_err());

    // Extra alternate setting (interface 0, alt 1) must fail closed.
    let mut extra_alt = cfg.clone();
    extra_alt.extend_from_slice(&[9, 4, 0, 1, 0, 0xff, 0, 0, 0]);
    let extra_alt_len = u16::try_from(extra_alt.len()).unwrap().to_le_bytes();
    extra_alt[2] = extra_alt_len[0];
    extra_alt[3] = extra_alt_len[1];
    assert!(validate_pl2303gt_topology(&extra_alt).is_err());

    // Duplicate interface 0 alt 0 descriptor must fail closed.
    let mut dup_iface = cfg.clone();
    dup_iface.extend_from_slice(&[9, 4, 0, 0, 3, 0xff, 0, 0, 0]);
    let dup_len = u16::try_from(dup_iface.len()).unwrap().to_le_bytes();
    dup_iface[2] = dup_len[0];
    dup_iface[3] = dup_len[1];
    assert!(validate_pl2303gt_topology(&dup_iface).is_err());

    // Stray endpoint descriptor before interface 0 must fail closed.
    let mut stray_ep = vec![9, 2, 0, 0, 1, 1, 0, 0xa0, 50];
    stray_ep.extend_from_slice(&[7, 5, 0x81, 3, 10, 0, 1]);
    stray_ep.extend_from_slice(&cfg[9..]);
    let stray_len = u16::try_from(stray_ep.len()).unwrap().to_le_bytes();
    stray_ep[2] = stray_len[0];
    stray_ep[3] = stray_len[1];
    assert!(validate_pl2303gt_topology(&stray_ep).is_err());
}

#[cfg(target_os = "linux")]
mod linux_tests {
    use std::{
        cell::{Cell, RefCell},
        collections::VecDeque,
        error::Error,
        fs::{self, File},
        io,
        mem::size_of,
        rc::Rc,
        time::Duration,
    };

    use crate::{
        pl2303_usbfs::{
            Pl2303ReadOnlyUsbfsBackend, USBDEVFS_BULK, USBDEVFS_CLAIMINTERFACE, USBDEVFS_CONTROL,
            USBDEVFS_RELEASEINTERFACE, UsbdevfsBulkTransfer, UsbdevfsCtrlTransfer, control_in,
            open_usbfs_character_device,
        },
        pl2303_usbfs_artifact::{
            FIELD_ARTIFACT_ORIGIN, FIELD_ARTIFACT_PURPOSE, FinalizedPl2303FieldCapture,
            MAX_ENTRIES, MAX_TRANSFER_ERROR_BYTES, PL2303_LINE_9600_8N1, Pl2303CaptureEndReason,
            Pl2303CaptureOutcome, read_and_verify_artifact_file,
        },
        pl2303_usbfs_field_runner::{
            acquire_with_backend, execution_banner, parse_args, plan_banner, run_with_backend,
        },
        unique_test_path, valid_configuration_descriptor_bytes, valid_device_descriptor_bytes,
    };

    struct FakeClaimGuard {
        released: Rc<Cell<usize>>,
    }

    impl Drop for FakeClaimGuard {
        fn drop(&mut self) {
            self.released.set(self.released.get() + 1);
        }
    }

    struct FakePl2303Backend {
        device_descriptor: [u8; 18],
        configuration: Vec<u8>,
        claim_error: Option<String>,
        line_coding: [u8; 7],
        flow_register_0a: u8,
        reads: RefCell<VecDeque<io::Result<Vec<u8>>>>,
        claimed: Rc<Cell<usize>>,
        released: Rc<Cell<usize>>,
        line_reads: Cell<usize>,
        flow_reads: Cell<usize>,
        bulk_reads: Cell<usize>,
    }

    impl FakePl2303Backend {
        fn ready(reads: Vec<io::Result<Vec<u8>>>) -> Self {
            Self {
                device_descriptor: valid_device_descriptor_bytes(),
                configuration: valid_configuration_descriptor_bytes(),
                claim_error: None,
                line_coding: PL2303_LINE_9600_8N1,
                flow_register_0a: 0xff,
                reads: RefCell::new(VecDeque::from(reads)),
                claimed: Rc::new(Cell::new(0)),
                released: Rc::new(Cell::new(0)),
                line_reads: Cell::new(0),
                flow_reads: Cell::new(0),
                bulk_reads: Cell::new(0),
            }
        }
    }

    impl Pl2303ReadOnlyUsbfsBackend for FakePl2303Backend {
        type ClaimGuard<'a>
            = FakeClaimGuard
        where
            Self: 'a;

        fn read_device_descriptor(&mut self) -> Result<[u8; 18], Box<dyn Error>> {
            Ok(self.device_descriptor)
        }

        fn read_single_configuration(
            &mut self,
            configuration_count: u8,
        ) -> Result<Vec<u8>, Box<dyn Error>> {
            if configuration_count != 1 {
                return Err(format!("expected 1 configuration, got {configuration_count}").into());
            }
            Ok(self.configuration.clone())
        }

        fn claim_interface(&self, interface: u32) -> Result<Self::ClaimGuard<'_>, Box<dyn Error>> {
            assert_eq!(interface, 0);
            if let Some(error) = &self.claim_error {
                return Err(error.clone().into());
            }
            self.claimed.set(self.claimed.get() + 1);
            Ok(FakeClaimGuard {
                released: Rc::clone(&self.released),
            })
        }

        fn read_line_coding(&self) -> Result<[u8; 7], Box<dyn Error>> {
            self.line_reads.set(self.line_reads.get() + 1);
            Ok(self.line_coding)
        }

        fn read_hxn_flow_control(&self) -> Result<u8, Box<dyn Error>> {
            self.flow_reads.set(self.flow_reads.get() + 1);
            Ok(self.flow_register_0a)
        }

        fn bulk_in_rx(&self, buffer: &mut [u8], timeout_ms: u32) -> io::Result<usize> {
            assert!((1..=250).contains(&timeout_ms));
            self.bulk_reads.set(self.bulk_reads.get() + 1);
            match self.reads.borrow_mut().pop_front() {
                Some(Ok(chunk)) => {
                    assert!(chunk.len() <= buffer.len());
                    buffer[..chunk.len()].copy_from_slice(&chunk);
                    Ok(chunk.len())
                }
                Some(Err(err)) => Err(err),
                None => Err(io::Error::from_raw_os_error(libc::ETIMEDOUT)),
            }
        }
    }

    fn field_arguments() -> Vec<String> {
        [
            "--assurance",
            "software-rx-only",
            "--profile",
            "historical-9600-8n1",
            "--usb-node",
            "/dev/bus/usb/001/002",
            "--output",
            "/tmp/lce-pl2303-field-test.json",
            "--duration-seconds",
            "1",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn remove_argument_pair(arguments: &mut Vec<String>, name: &str) {
        let index = arguments
            .iter()
            .position(|argument| argument == name)
            .unwrap();
        arguments.drain(index..=index + 1);
    }

    fn replace_argument_value(arguments: &mut [String], name: &str, value: &str) {
        let index = arguments
            .iter()
            .position(|argument| argument == name)
            .unwrap();
        arguments[index + 1] = value.to_owned();
    }

    #[test]
    fn field_ioctl_numbers_and_read_only_control_guard() {
        assert_eq!(size_of::<UsbdevfsCtrlTransfer>(), 24);
        assert_eq!(size_of::<UsbdevfsBulkTransfer>(), 24);
        assert_eq!(USBDEVFS_CONTROL, 0xc018_5500);
        assert_eq!(USBDEVFS_BULK, 0xc018_5502);
        assert_eq!(USBDEVFS_CLAIMINTERFACE, 0x8004_550f);
        assert_eq!(USBDEVFS_RELEASEINTERFACE, 0x8004_5510);

        // Even the internal read-only control_in helper refuses EVERY non-IN request_type
        // (bit 7 = 0): class OUT (0x21: SET_LINE_CODING/SET_CONTROL_LINE_STATE/SEND_BREAK),
        // vendor OUT (0x40: HXN flow/reset write), standard OUT (0x00), and all other 0x00..=0x7f.
        let file = File::open("/dev/null").unwrap();
        for forbidden_out_reqtype in 0x00_u8..=0x7f {
            let err = control_in(&file, forbidden_out_reqtype, 0x20, 0, 0, 7)
                .unwrap_err()
                .to_string();
            assert!(
                err.contains("non-IN"),
                "unexpected error for 0x{forbidden_out_reqtype:02x}: {err}"
            );
        }

        // Regular files, symlinks, and non-usbfs character devices (/dev/null, major 1 != 189)
        // are all rejected before any descriptor read or ioctl.
        let tmp = unique_test_path("regular-file");
        fs::write(&tmp, b"not a usb device").unwrap();
        let err = open_usbfs_character_device(&tmp).unwrap_err().to_string();
        assert!(err.contains("character device"), "unexpected error: {err}");

        let link = unique_test_path("symlink-usb");
        std::os::unix::fs::symlink("/dev/null", &link).unwrap();
        assert!(
            open_usbfs_character_device(&link).is_err(),
            "symlinks must be rejected via O_NOFOLLOW"
        );
        fs::remove_file(&link).unwrap();
        fs::remove_file(&tmp).unwrap();

        let dev_null_err = open_usbfs_character_device(std::path::Path::new("/dev/null"))
            .unwrap_err()
            .to_string();
        assert!(
            dev_null_err.contains("major 189"),
            "unexpected error for /dev/null: {dev_null_err}"
        );
    }

    #[test]
    fn field_cli_requires_exact_assurance_profile_path_bounds_and_no_duplicates() {
        let mut missing_assurance = field_arguments();
        remove_argument_pair(&mut missing_assurance, "--assurance");
        assert!(parse_args(missing_assurance).is_err());

        for bad_assurance in ["pl2303-serial-payload-rx-only", "physical-rx-only", ""] {
            let mut args = field_arguments();
            replace_argument_value(&mut args, "--assurance", bad_assurance);
            assert!(parse_args(args).is_err());
        }

        let mut missing_profile = field_arguments();
        remove_argument_pair(&mut missing_profile, "--profile");
        assert!(parse_args(missing_profile).is_err());

        for bad_profile in ["115200-8n1", "9600-8n1", ""] {
            let mut args = field_arguments();
            replace_argument_value(&mut args, "--profile", bad_profile);
            assert!(parse_args(args).is_err());
        }

        // Field runner does not accept --context or generic overrides.
        for extra in [
            ("--context", "off-elevator-adapter-validation"),
            ("--baud", "9600"),
            ("--parity", "none"),
        ] {
            let mut args = field_arguments();
            args.extend([extra.0.to_owned(), extra.1.to_owned()]);
            assert!(parse_args(args).is_err());
        }

        // Invalid USB node paths rejected (wrong depth, non-numeric, traversal, newline injection).
        for bad_node in [
            "/dev/ttyUSB0",
            "001/002",
            "/dev/bus/usb",
            "/dev/bus/usb/",
            "/dev/bus/usb/001",
            "/dev/bus/usb/001/002/003",
            "/dev/bus/usb/foo/bar",
            "/dev/bus/usb/001/002\nINJECTED=true",
            "/dev/bus/usb/12345/002",
            "/dev/bus/usb/../ttyUSB0",
            "/dev/bus/usb/./001/002",
            "/dev/bus/usb//001/002",
            "/dev/bus/usb/001/002/",
        ] {
            let mut args = field_arguments();
            replace_argument_value(&mut args, "--usb-node", bad_node);
            assert!(parse_args(args).is_err(), "expected error for {bad_node:?}");
        }

        // Missing required flags, empty output, and trailing flag with missing value rejected.
        for missing_flag in ["--usb-node", "--output", "--duration-seconds"] {
            let mut args = field_arguments();
            remove_argument_pair(&mut args, missing_flag);
            assert!(
                parse_args(args).is_err(),
                "expected error missing {missing_flag}"
            );
        }
        let mut empty_output = field_arguments();
        replace_argument_value(&mut empty_output, "--output", "");
        assert!(parse_args(empty_output).is_err());

        let mut dangling_flag = field_arguments();
        remove_argument_pair(&mut dangling_flag, "--output");
        dangling_flag.push("--output".to_owned());
        assert!(parse_args(dangling_flag).is_err());

        // Duration bounds 1..=300 enforced.
        for bad_duration in ["0", "301", "-1", "abc"] {
            let mut args = field_arguments();
            replace_argument_value(&mut args, "--duration-seconds", bad_duration);
            assert!(parse_args(args).is_err());
        }

        // Duplicate singleton arguments rejected (including contradictory duplicates).
        for (flag, value) in [
            ("--assurance", "software-rx-only"),
            ("--profile", "historical-9600-8n1"),
            ("--usb-node", "/dev/bus/usb/001/003"),
            ("--output", "/tmp/other.json"),
            ("--duration-seconds", "5"),
        ] {
            let mut args = field_arguments();
            args.extend([flag.to_owned(), value.to_owned()]);
            let err = parse_args(args).unwrap_err().to_string();
            assert_eq!(err, format!("duplicate argument {flag:?}"));
        }

        let mut contradictory = field_arguments();
        replace_argument_value(&mut contradictory, "--assurance", "physical-rx-only");
        contradictory.extend(["--assurance".to_owned(), "software-rx-only".to_owned()]);
        assert_eq!(
            parse_args(contradictory).unwrap_err().to_string(),
            "duplicate argument \"--assurance\""
        );

        let mut duplicate_plan = field_arguments();
        duplicate_plan.extend(["--plan".to_owned(), "--plan".to_owned()]);
        assert_eq!(
            parse_args(duplicate_plan).unwrap_err().to_string(),
            "duplicate argument \"--plan\""
        );
    }

    #[test]
    fn field_plan_performs_zero_hardware_io_creates_no_artifact_and_generates_no_session() {
        let output_path = unique_test_path("field-plan");
        let mut args = field_arguments();
        replace_argument_value(&mut args, "--usb-node", "/dev/bus/usb/999/999");
        replace_argument_value(&mut args, "--output", output_path.to_str().unwrap());
        args.push("--plan".to_owned());

        let parsed = parse_args(args.clone()).unwrap();
        let banner = plan_banner(&parsed);
        for expected in [
            "mode: PLAN_ONLY",
            "origin: FIELD_EVIDENCE_CANDIDATE",
            "purpose: ANDROID_USBFS_SOFTWARE_RX_ONLY_FIELD_CAPTURE",
            "SOFTWARE_RX_ONLY=true",
            "APPLICATION_PROTOCOL_TX_REQUESTED=false",
            "SERIAL_PAYLOAD_TX_REQUESTED=false",
            "USB_CONTROL_OUT_REQUESTED=false",
            "LINE_CODING_WRITE_ALLOWED=false",
            "FLOW_CONTROL_WRITE_ALLOWED=false",
            "USB_BULK_OUT_ENDPOINT_USED=false",
            "MODEM_CONTROL_REQUESTED=false",
            "BREAK_REQUESTED=false",
            "DEVICE_RESET_REQUESTED=false",
            "ENDPOINT_RESET_REQUESTED=false",
            "KERNEL_USB_STACK_SIDE_EFFECT_FREE=false/unproven",
            "PHYSICALLY_PASSIVE=false/unproven",
            "REAL_LCE_COMPATIBLE=unproven",
            "SOFTWARE_AUTHORIZES_FIELD_SESSION=false",
            "real_hardware_opened: false",
            "session_id_generated: false",
            "artifact_created: false",
        ] {
            assert!(banner.contains(expected), "missing {expected:?}");
        }

        let open_called = Cell::new(false);
        let session_called = Cell::new(false);
        run_with_backend(
            args,
            |_| -> Result<FakePl2303Backend, Box<dyn Error>> {
                open_called.set(true);
                panic!("--plan must never open hardware");
            },
            || {
                session_called.set(true);
                panic!("--plan must never generate a live session ID");
            },
            |_, _, _| panic!("--plan must never execute capture"),
        )
        .unwrap();

        assert!(!open_called.get());
        assert!(!session_called.get());
        assert!(!output_path.exists());

        // Execution banner must not falsely claim hardware was already opened before open().
        let exec_banner = execution_banner(&parsed);
        assert!(!exec_banner.contains("real_hardware_opened: true"));
        assert!(exec_banner.contains("real_hardware_open_requested: true"));
    }

    #[test]
    fn field_policy_rejects_mismatched_line_coding_with_no_set_line_coding_and_cleans_up() {
        let output_path = unique_test_path("bad-line-coding");
        let mut args = field_arguments();
        replace_argument_value(&mut args, "--output", output_path.to_str().unwrap());

        let claimed = Rc::new(Cell::new(0));
        let released = Rc::new(Cell::new(0));
        let claimed_ref = Rc::clone(&claimed);
        let released_ref = Rc::clone(&released);

        let err = run_with_backend(
            args,
            |_| {
                let mut backend = FakePl2303Backend::ready(Vec::new());
                // 115200/8N1 instead of 9600/8N1
                backend.line_coding = [0x00, 0xc2, 0x01, 0x00, 0x00, 0x00, 0x08];
                backend.claimed = claimed_ref;
                backend.released = released_ref;
                Ok(backend)
            },
            || Ok("r3a-pl2303-field-test-bad-line".to_owned()),
            |args, backend, session_id| {
                acquire_with_backend(args, backend, session_id, || {
                    panic!("capture clock must not start when line coding preflight fails");
                    #[allow(unreachable_code)]
                    || Duration::ZERO
                })
            },
        )
        .unwrap_err()
        .to_string();

        assert!(
            err.contains("refuses SET_LINE_CODING"),
            "unexpected error: {err}"
        );
        assert_eq!(claimed.get(), 1);
        assert_eq!(
            released.get(),
            1,
            "interface claim must be released on failure"
        );
        assert!(
            !output_path.exists(),
            "reserved output must be cleaned up on failure"
        );
    }

    #[test]
    fn field_policy_rejects_non_none_flow_control_with_no_write_and_cleans_up() {
        for bad_flow in [0xfa_u8, 0xee_u8, 0x00_u8, 0x18_u8] {
            let output_path = unique_test_path("bad-flow");
            let mut args = field_arguments();
            replace_argument_value(&mut args, "--output", output_path.to_str().unwrap());

            let released = Rc::new(Cell::new(0));
            let released_ref = Rc::clone(&released);

            let err = run_with_backend(
                args,
                |_| {
                    let mut backend = FakePl2303Backend::ready(Vec::new());
                    backend.flow_register_0a = bad_flow;
                    backend.released = released_ref;
                    Ok(backend)
                },
                || Ok("r3a-pl2303-field-test-bad-flow".to_owned()),
                |args, backend, session_id| {
                    acquire_with_backend(args, backend, session_id, || {
                        panic!("capture clock must not start when flow-control preflight fails");
                        #[allow(unreachable_code)]
                        || Duration::ZERO
                    })
                },
            )
            .unwrap_err()
            .to_string();

            assert!(
                err.contains("not already NONE") && err.contains("refuses modification"),
                "unexpected error for flow 0x{bad_flow:02x}: {err}"
            );
            assert_eq!(released.get(), 1);
            assert!(!output_path.exists());
        }
    }

    #[test]
    fn field_policy_fails_closed_on_identity_topology_and_claim_errors() {
        // Identity mismatch
        let args = parse_args(field_arguments()).unwrap();
        let mut wrong_vid = FakePl2303Backend::ready(Vec::new());
        wrong_vid.device_descriptor[8] = 0x7c;
        assert!(
            acquire_with_backend(&args, &mut wrong_vid, "sid".into(), || {
                panic!("capture clock must not start on identity mismatch");
                #[allow(unreachable_code)]
                || Duration::ZERO
            })
            .unwrap_err()
            .to_string()
            .contains("identity mismatch")
        );

        // Topology mismatch
        let mut wrong_topology = FakePl2303Backend::ready(Vec::new());
        wrong_topology.configuration[34] = 0x84;
        assert!(
            acquire_with_backend(&args, &mut wrong_topology, "sid".into(), || {
                panic!("capture clock must not start on topology mismatch");
                #[allow(unreachable_code)]
                || Duration::ZERO
            })
            .is_err()
        );

        // Claim EBUSY failure without detach/reset
        let mut busy = FakePl2303Backend::ready(Vec::new());
        busy.claim_error = Some("cannot claim PL2303GT interface 0 (EBUSY)".into());
        assert!(
            acquire_with_backend(&args, &mut busy, "sid".into(), || {
                panic!("capture clock must not start on claim error");
                #[allow(unreachable_code)]
                || Duration::ZERO
            })
            .unwrap_err()
            .to_string()
            .contains("EBUSY")
        );
        assert_eq!(busy.line_reads.get(), 0);
        assert_eq!(busy.flow_reads.get(), 0);
        assert_eq!(busy.bulk_reads.get(), 0);
    }

    #[test]
    fn zero_byte_completed_field_session_becomes_passive_silent_and_verifies_offline() {
        let output_path = unique_test_path("field-passive-silent");
        let mut args = field_arguments();
        replace_argument_value(&mut args, "--output", output_path.to_str().unwrap());

        let released = Rc::new(Cell::new(0));
        let released_ref = Rc::clone(&released);

        run_with_backend(
            args,
            |_| {
                let mut backend = FakePl2303Backend::ready(vec![
                    Err(io::Error::from_raw_os_error(libc::ETIMEDOUT)),
                    Ok(Vec::new()),
                    Err(io::Error::from_raw_os_error(libc::EINTR)),
                ]);
                // Verify 0x1c (exact NONE mask bits set) is accepted in addition to 0xff.
                backend.flow_register_0a = 0x1c;
                backend.released = released_ref;
                Ok(backend)
            },
            || Ok("r3a-pl2303-field-silent-0001".to_owned()),
            |args, backend, session_id| {
                let clock_started = Cell::new(false);
                let result = acquire_with_backend(args, backend, session_id, || {
                    clock_started.set(true);
                    let mut tick = 0u64;
                    move || {
                        let now = Duration::from_millis(tick * 250);
                        tick += 1;
                        now
                    }
                });
                assert!(clock_started.get());
                assert_eq!(backend.line_reads.get(), 1);
                assert_eq!(backend.flow_reads.get(), 1);
                assert!(backend.bulk_reads.get() >= 3);
                result
            },
        )
        .unwrap();

        assert_eq!(released.get(), 1);
        assert!(output_path.exists());

        let encoded = fs::read(&output_path).unwrap();
        let capture = FinalizedPl2303FieldCapture::from_json_bytes(&encoded).unwrap();
        let body = capture.body();
        assert_eq!(body.origin, FIELD_ARTIFACT_ORIGIN);
        assert_eq!(body.purpose, FIELD_ARTIFACT_PURPOSE);
        assert_eq!(body.outcome, Pl2303CaptureOutcome::PassiveSilent);
        assert_eq!(body.end_reason, Pl2303CaptureEndReason::DurationElapsed);
        assert_eq!(body.raw_bytes, 0);
        assert!(body.entries.is_empty());
        assert_eq!(body.ended_at_micros, 1_000_000);
        assert_eq!(body.observed_line_coding, PL2303_LINE_9600_8N1);
        assert_eq!(body.observed_hxn_flow_control_register_0a, 0x1c);
        assert!(body.software_rx_only);
        assert!(!body.application_protocol_tx_requested);
        assert!(!body.serial_payload_tx_requested);
        assert!(!body.usb_control_out_requested);
        assert!(!body.line_coding_write_requested);
        assert!(!body.flow_control_write_requested);
        assert!(!body.usb_bulk_out_endpoint_used);
        assert!(!body.modem_control_requested);
        assert!(!body.break_requested);
        assert!(!body.device_reset_requested);
        assert!(!body.endpoint_reset_requested);
        assert_eq!(body.kernel_usb_stack_side_effect_free, "false/unproven");
        assert_eq!(body.physical_passivity, "false/unproven");
        assert_eq!(body.real_lce_compatibility, "unproven");

        let inspected = read_and_verify_artifact_file(&output_path).unwrap();
        assert!(
            inspected
                .format_inspection_report()
                .contains("outcome: PASSIVE_SILENT")
        );
        fs::remove_file(output_path).unwrap();
    }

    #[test]
    fn non_zero_rx_bytes_are_preserved_exactly_and_early_disconnect_is_not_passive_silent() {
        let chunk_a = b"synthetic banner\r\n?\r\n".to_vec();
        let chunk_b = b"VTEST1\r\n\x00\xff\x11\x13binary\r\n".to_vec();
        let mut expected_bytes = chunk_a.clone();
        expected_bytes.extend_from_slice(&chunk_b);

        let output_path = unique_test_path("field-bytes");
        let mut args = field_arguments();
        replace_argument_value(&mut args, "--output", output_path.to_str().unwrap());

        run_with_backend(
            args,
            |_| {
                Ok(FakePl2303Backend::ready(vec![
                    Ok(chunk_a.clone()),
                    Ok(Vec::new()),
                    Err(io::Error::from_raw_os_error(libc::ETIMEDOUT)),
                    Ok(chunk_b.clone()),
                ]))
            },
            || Ok("r3a-pl2303-field-bytes-0001".to_owned()),
            |args, backend, session_id| {
                acquire_with_backend(args, backend, session_id, || {
                    let mut tick = 0u64;
                    move || {
                        let now = Duration::from_millis(tick * 200);
                        tick += 1;
                        now
                    }
                })
            },
        )
        .unwrap();

        let encoded = fs::read(&output_path).unwrap();
        let capture = FinalizedPl2303FieldCapture::from_json_bytes(&encoded).unwrap();
        let body = capture.body();
        assert_eq!(body.outcome, Pl2303CaptureOutcome::BytesCaptured);
        assert_eq!(body.end_reason, Pl2303CaptureEndReason::DurationElapsed);
        assert_eq!(body.raw_bytes, expected_bytes.len());
        assert_eq!(body.entries.len(), 2);
        let flattened: Vec<u8> = body
            .entries
            .iter()
            .flat_map(|entry| entry.bytes.iter().copied())
            .collect();
        assert_eq!(flattened, expected_bytes);
        assert!(body.entries[0].observed_at_micros <= body.entries[1].observed_at_micros);
        fs::remove_file(output_path).unwrap();

        // Zero-byte early disconnect becomes ENDED_WITHOUT_PAYLOAD, NOT PASSIVE_SILENT.
        let parsed = parse_args(field_arguments()).unwrap();
        let mut disconnected =
            FakePl2303Backend::ready(vec![Err(io::Error::from_raw_os_error(libc::ENODEV))]);
        let capture = acquire_with_backend(&parsed, &mut disconnected, "sid-enodev".into(), || {
            let mut tick = 0u64;
            move || {
                let now = Duration::from_millis(tick * 100);
                tick += 1;
                now
            }
        })
        .unwrap();
        assert_eq!(
            capture.body().end_reason,
            Pl2303CaptureEndReason::DeviceDisconnected
        );
        assert_eq!(
            capture.body().outcome,
            Pl2303CaptureOutcome::EndedWithoutPayload
        );
        assert_eq!(capture.body().raw_bytes, 0);

        // Zero-byte transfer error -> TRANSFER_ERROR + ENDED_WITHOUT_PAYLOAD.
        let mut zero_io_err =
            FakePl2303Backend::ready(vec![Err(io::Error::from_raw_os_error(libc::EIO))]);
        let capture = acquire_with_backend(&parsed, &mut zero_io_err, "sid-eio-0".into(), || {
            || Duration::from_millis(50)
        })
        .unwrap();
        assert_eq!(
            capture.body().end_reason,
            Pl2303CaptureEndReason::TransferError
        );
        assert_eq!(
            capture.body().outcome,
            Pl2303CaptureOutcome::EndedWithoutPayload
        );
        assert!(capture.body().transfer_error.is_some());
        let rt = FinalizedPl2303FieldCapture::from_json_bytes(&capture.to_json_bytes().unwrap())
            .unwrap();
        assert_eq!(rt, capture);

        // Post-payload transfer error with multiline/long message preserves bytes and sanitizes error.
        let mut partial_io_err = FakePl2303Backend::ready(vec![
            Ok(b"partial".to_vec()),
            Err(io::Error::other(format!(
                "kernel\nerror\t{}",
                "z".repeat(600)
            ))),
        ]);
        let capture =
            acquire_with_backend(&parsed, &mut partial_io_err, "sid-eio-1".into(), || {
                || Duration::from_millis(50)
            })
            .unwrap();
        assert_eq!(
            capture.body().end_reason,
            Pl2303CaptureEndReason::TransferError
        );
        assert_eq!(capture.body().outcome, Pl2303CaptureOutcome::BytesCaptured);
        assert_eq!(capture.body().raw_bytes, 7);
        let err_text = capture.body().transfer_error.as_deref().unwrap();
        assert!(err_text.len() <= MAX_TRANSFER_ERROR_BYTES);
        assert!(!err_text.chars().any(char::is_control));
        let rt = FinalizedPl2303FieldCapture::from_json_bytes(&capture.to_json_bytes().unwrap())
            .unwrap();
        assert_eq!(rt, capture);
    }

    #[test]
    fn field_capture_enforces_entry_limit_bound() {
        let parsed = parse_args(field_arguments()).unwrap();
        let reads = (0..MAX_ENTRIES + 5).map(|_| Ok(vec![0x41_u8])).collect();
        let mut backend = FakePl2303Backend::ready(reads);
        let capture = acquire_with_backend(&parsed, &mut backend, "sid-limit".into(), || {
            || Duration::from_millis(10)
        })
        .unwrap();
        assert_eq!(
            capture.body().end_reason,
            Pl2303CaptureEndReason::EntryLimit
        );
        assert_eq!(capture.body().entries.len(), MAX_ENTRIES);
        assert_eq!(capture.body().raw_bytes, MAX_ENTRIES);
        assert_eq!(capture.body().outcome, Pl2303CaptureOutcome::BytesCaptured);
    }

    #[test]
    fn field_runner_preserves_existing_output_and_cleans_up_on_open_error() {
        let existing = unique_test_path("no-overwrite");
        fs::write(&existing, b"existing field artifact").unwrap();

        let mut args = field_arguments();
        replace_argument_value(&mut args, "--output", existing.to_str().unwrap());

        let open_called = Cell::new(false);
        assert!(
            run_with_backend(
                args,
                |_| -> Result<FakePl2303Backend, Box<dyn Error>> {
                    open_called.set(true);
                    panic!("must not open hardware when output already exists");
                },
                || Ok("sid".into()),
                |_, _, _| unreachable!(),
            )
            .is_err()
        );
        assert!(!open_called.get());
        assert_eq!(fs::read(&existing).unwrap(), b"existing field artifact");
        fs::remove_file(existing).unwrap();

        let cleanup_path = unique_test_path("open-error-cleanup");
        let mut args = field_arguments();
        replace_argument_value(&mut args, "--output", cleanup_path.to_str().unwrap());
        assert!(
            run_with_backend(
                args,
                |_| -> Result<FakePl2303Backend, Box<dyn Error>> {
                    Err("simulated open error".into())
                },
                || Ok("sid".into()),
                |_, _, _| unreachable!(),
            )
            .is_err()
        );
        assert!(!cleanup_path.exists());
    }
}
