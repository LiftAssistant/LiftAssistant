use std::{error::Error, fmt, fs::File, io::Read, path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const PL2303_VID: u16 = 0x067b;
pub const PL2303_PID: u16 = 0x23c3;
pub const PL2303_BCD_DEVICE: u16 = 0x0305;
pub const PL2303_INTERFACE: u32 = 0;
pub const PL2303_BULK_IN: u32 = 0x83;
pub const PL2303_LINE_9600_8N1: [u8; 7] = [0x80, 0x25, 0x00, 0x00, 0x00, 0x00, 0x08];
pub const PL2303_HXN_FLOW_CONTROL_MASK: u8 = 0x1c;
pub const PL2303_HXN_FLOW_CONTROL_NONE: u8 = 0x1c;

pub const HISTORICAL_9600_8N1_PROFILE: &str = "historical-9600-8n1";
pub const FIELD_SOFTWARE_RX_ONLY_ASSURANCE: &str = "software-rx-only";

pub const FIELD_ARTIFACT_FORMAT_VERSION: u16 = 1;
pub const FIELD_ARTIFACT_ORIGIN: &str = "FIELD_EVIDENCE_CANDIDATE";
pub const FIELD_ARTIFACT_PURPOSE: &str = "ANDROID_USBFS_SOFTWARE_RX_ONLY_FIELD_CAPTURE";
pub const FIELD_ACQUISITION_LAYER: &str = "LINUX_USBFS_PL2303GT_BULK_IN_RX";

pub const OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION: u16 = 1;
pub const OFF_ELEVATOR_ARTIFACT_PURPOSE: &str = "OFF_ELEVATOR_ADAPTER_PLATFORM_VALIDATION";
pub const OFF_ELEVATOR_CONTEXT: &str = "off-elevator-adapter-validation";

pub const USBFS_FD_ACCESS_VALUE: &str = "READ_WRITE_REQUIRED_BY_USBFS";
pub const UNPROVEN_FALSE: &str = "false/unproven";
pub const UNPROVEN: &str = "unproven";

pub const MAX_DURATION_SECONDS: u16 = 300;
pub const MAX_ENTRIES: usize = 4096;
pub const MAX_ENTRY_BYTES: usize = 64;
pub const MAX_RAW_BYTES: usize = 1024 * 1024;
pub const MAX_SERIALIZED_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_SESSION_ID_BYTES: usize = 128;
pub const MAX_TRANSFER_ERROR_BYTES: usize = 512;
pub const MAX_USB_NODE_BYTES: usize = 4096;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303DeviceDescriptor {
    pub device_class: u8,
    pub device_protocol: u8,
    pub device_subclass: u8,
    pub device_version: u16,
    pub product_id: u16,
    pub usb_version: u16,
    pub vendor_id: u16,
}

impl Pl2303DeviceDescriptor {
    pub fn from_raw(raw: &[u8; 18]) -> Result<Self, Box<dyn Error>> {
        if raw[0] != 18 || raw[1] != 1 {
            return Err(format!(
                "unexpected USB device descriptor header: {:02x?}",
                &raw[..2]
            )
            .into());
        }
        Ok(Self {
            device_class: raw[4],
            device_protocol: raw[6],
            device_subclass: raw[5],
            device_version: u16::from_le_bytes([raw[12], raw[13]]),
            product_id: u16::from_le_bytes([raw[10], raw[11]]),
            usb_version: u16::from_le_bytes([raw[2], raw[3]]),
            vendor_id: u16::from_le_bytes([raw[8], raw[9]]),
        })
    }

    pub fn validate_reviewed_pl2303gt(&self) -> Result<(), Box<dyn Error>> {
        if (self.vendor_id, self.product_id, self.device_version)
            != (PL2303_VID, PL2303_PID, PL2303_BCD_DEVICE)
        {
            return Err(format!(
                "USB identity mismatch: {:04x}:{:04x} bcdDevice={:04x}; expected {PL2303_VID:04x}:{PL2303_PID:04x} bcdDevice={PL2303_BCD_DEVICE:04x}",
                self.vendor_id, self.product_id, self.device_version,
            )
            .into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303EndpointDescriptor {
    pub address: u8,
    pub interval: u8,
    pub max_packet_size: u16,
    pub transfer_type: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303ConfigurationTopology {
    pub endpoints: Vec<Pl2303EndpointDescriptor>,
    pub interface: u8,
    pub interface_class: u8,
    pub interface_protocol: u8,
    pub interface_subclass: u8,
    pub verified: bool,
}

impl Pl2303ConfigurationTopology {
    pub fn expected() -> Self {
        Self {
            endpoints: vec![
                Pl2303EndpointDescriptor {
                    address: 0x81,
                    interval: 1,
                    max_packet_size: 10,
                    transfer_type: "INTERRUPT_IN".to_owned(),
                },
                Pl2303EndpointDescriptor {
                    address: 0x02,
                    interval: 0,
                    max_packet_size: 64,
                    transfer_type: "BULK_OUT_PRESENT_BUT_UNUSED".to_owned(),
                },
                Pl2303EndpointDescriptor {
                    address: 0x83,
                    interval: 0,
                    max_packet_size: 64,
                    transfer_type: "BULK_IN_RX".to_owned(),
                },
            ],
            interface: 0,
            interface_class: 0xff,
            interface_protocol: 0,
            interface_subclass: 0,
            verified: true,
        }
    }

    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        if *self != Self::expected() {
            return Err(
                "USB configuration topology does not match reviewed PL2303GT layout".into(),
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303RxEntry {
    pub bytes: Vec<u8>,
    pub observed_at_micros: u64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Pl2303CaptureEndReason {
    DurationElapsed,
    DeviceDisconnected,
    TransferError,
    EntryLimit,
    AggregateByteLimit,
}

impl Pl2303CaptureEndReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DurationElapsed => "DURATION_ELAPSED",
            Self::DeviceDisconnected => "DEVICE_DISCONNECTED",
            Self::TransferError => "TRANSFER_ERROR",
            Self::EntryLimit => "ENTRY_LIMIT",
            Self::AggregateByteLimit => "AGGREGATE_BYTE_LIMIT",
        }
    }
}

impl fmt::Display for Pl2303CaptureEndReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Pl2303CaptureOutcome {
    BytesCaptured,
    PassiveSilent,
    EndedWithoutPayload,
}

impl Pl2303CaptureOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BytesCaptured => "BYTES_CAPTURED",
            Self::PassiveSilent => "PASSIVE_SILENT",
            Self::EndedWithoutPayload => "ENDED_WITHOUT_PAYLOAD",
        }
    }

    pub const fn derive(raw_bytes: usize, end_reason: Pl2303CaptureEndReason) -> Self {
        if raw_bytes != 0 {
            Self::BytesCaptured
        } else if matches!(end_reason, Pl2303CaptureEndReason::DurationElapsed) {
            Self::PassiveSilent
        } else {
            Self::EndedWithoutPayload
        }
    }
}

impl fmt::Display for Pl2303CaptureOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Canonical body for the dedicated Android/DroidSpaces PL2303GT software-RX-only
/// field capture artifact. Fields are kept in strict alphabetical order so compact
/// Rust serialization matches sorted-key JSON verification byte-for-byte.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303FieldCaptureBody {
    pub acquisition_layer: String,
    pub application_protocol_tx_requested: bool,
    pub assurance_acknowledgement: String,
    pub auto_discovery: bool,
    pub baud_scan: bool,
    pub break_requested: bool,
    pub bulk_in_endpoint: u32,
    pub configuration_topology: Pl2303ConfigurationTopology,
    pub descriptor: Pl2303DeviceDescriptor,
    pub device_reset_requested: bool,
    pub end_reason: Pl2303CaptureEndReason,
    pub ended_at_micros: u64,
    pub endpoint_reset_requested: bool,
    pub entries: Vec<Pl2303RxEntry>,
    pub flow_control_write_requested: bool,
    pub format_version: u16,
    pub hxn_flow_control_none_verified: bool,
    pub interface_number: u32,
    pub kernel_usb_stack_side_effect_free: String,
    pub line_coding_verified_9600_8n1: bool,
    pub line_coding_write_requested: bool,
    pub modem_control_requested: bool,
    pub observed_hxn_flow_control_register_0a: u8,
    pub observed_line_coding: [u8; 7],
    pub origin: String,
    pub outcome: Pl2303CaptureOutcome,
    pub physical_passivity: String,
    pub purpose: String,
    pub raw_bytes: usize,
    pub real_lce_compatibility: String,
    pub requested_duration_seconds: u16,
    pub requested_profile: String,
    pub requested_usb_node: String,
    pub serial_payload_tx_requested: bool,
    pub session_id: String,
    pub software_rx_only: bool,
    pub transfer_error: Option<String>,
    pub unlock_or_terminal_navigation: bool,
    pub usb_bulk_out_endpoint_used: bool,
    pub usb_control_out_requested: bool,
    pub usbfs_fd_access: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Pl2303FieldCaptureEnvelope {
    capture: Pl2303FieldCaptureBody,
    sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinalizedPl2303FieldCapture {
    body: Pl2303FieldCaptureBody,
    sha256: String,
}

impl FinalizedPl2303FieldCapture {
    pub fn finalize(body: Pl2303FieldCaptureBody) -> Result<Self, Box<dyn Error>> {
        validate_field_body(&body)?;
        let encoded_body = serde_json::to_vec(&body)?;
        let sha256 = sha256_hex(&encoded_body);
        Ok(Self { body, sha256 })
    }

    pub fn body(&self) -> &Pl2303FieldCaptureBody {
        &self.body
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        let encoded = serde_json::to_vec(&Pl2303FieldCaptureEnvelope {
            capture: self.body.clone(),
            sha256: self.sha256.clone(),
        })?;
        if encoded.len() > MAX_SERIALIZED_BYTES {
            return Err(format!("serialized capture too large: {} bytes", encoded.len()).into());
        }
        Ok(encoded)
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        if bytes.len() > MAX_SERIALIZED_BYTES {
            return Err(format!("serialized capture too large: {} bytes", bytes.len()).into());
        }
        let envelope: Pl2303FieldCaptureEnvelope = serde_json::from_slice(bytes)?;
        validate_sha256_hex(&envelope.sha256)?;
        let expected = sha256_hex(&serde_json::to_vec(&envelope.capture)?);
        if envelope.sha256 != expected {
            return Err("artifact SHA-256 mismatch".into());
        }
        validate_field_body(&envelope.capture)?;
        Ok(Self {
            body: envelope.capture,
            sha256: envelope.sha256,
        })
    }
}

/// Body schema for the existing off-elevator PL2303GT adapter/platform validation
/// artifact (`lce_pl2303_usb_rx_capture`). Fields are sorted alphabetically to match
/// `serde_json::Value` canonical serialization.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pl2303OffElevatorCaptureBody {
    pub application_protocol_tx_requested: bool,
    pub auto_discovery: bool,
    pub baud_scan: bool,
    pub break_requested: bool,
    pub bulk_in_endpoint: u32,
    pub configuration_topology: Pl2303ConfigurationTopology,
    pub context_acknowledgement: String,
    pub descriptor: Pl2303DeviceDescriptor,
    pub device_reset_requested: bool,
    pub end_reason: Pl2303CaptureEndReason,
    pub ended_at_micros: u64,
    pub endpoint_reset_requested: bool,
    pub entries: Vec<Pl2303RxEntry>,
    pub flow_control_write_requested: bool,
    pub format_version: u16,
    pub hxn_flow_control_none_verified: bool,
    pub hxn_flow_control_register_0a: u8,
    pub interface_number: u32,
    pub line_coding_after: [u8; 7],
    pub line_coding_before: [u8; 7],
    pub modem_control_requested: bool,
    pub physical_passivity: String,
    pub purpose: String,
    pub raw_bytes: usize,
    pub real_controller_use_authorized: bool,
    pub real_lce_compatibility: String,
    pub requested_duration_seconds: u16,
    pub requested_profile: String,
    pub requested_usb_node: String,
    pub serial_payload_tx_requested: bool,
    pub session_id: String,
    pub transfer_error: Option<String>,
    pub unlock_or_terminal_navigation: bool,
    pub usb_bulk_out_endpoint_used: bool,
    pub usb_control_out_adapter_configuration_requested: bool,
    pub usb_control_out_operations: Vec<String>,
    pub usbfs_fd_access: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Pl2303OffElevatorCaptureEnvelope {
    capture: Pl2303OffElevatorCaptureBody,
    sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FinalizedPl2303OffElevatorCapture {
    body: Pl2303OffElevatorCaptureBody,
    sha256: String,
}

impl FinalizedPl2303OffElevatorCapture {
    pub fn finalize(body: Pl2303OffElevatorCaptureBody) -> Result<Self, Box<dyn Error>> {
        validate_off_elevator_body(&body)?;
        let encoded_body = serde_json::to_vec(&body)?;
        let sha256 = sha256_hex(&encoded_body);
        Ok(Self { body, sha256 })
    }

    pub fn body(&self) -> &Pl2303OffElevatorCaptureBody {
        &self.body
    }

    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    pub fn derived_outcome(&self) -> Pl2303CaptureOutcome {
        Pl2303CaptureOutcome::derive(self.body.raw_bytes, self.body.end_reason)
    }

    pub fn to_json_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        let encoded = serde_json::to_vec(&Pl2303OffElevatorCaptureEnvelope {
            capture: self.body.clone(),
            sha256: self.sha256.clone(),
        })?;
        if encoded.len() > MAX_SERIALIZED_BYTES {
            return Err(format!("serialized capture too large: {} bytes", encoded.len()).into());
        }
        Ok(encoded)
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        if bytes.len() > MAX_SERIALIZED_BYTES {
            return Err(format!("serialized capture too large: {} bytes", bytes.len()).into());
        }
        let envelope: Pl2303OffElevatorCaptureEnvelope = serde_json::from_slice(bytes)?;
        validate_sha256_hex(&envelope.sha256)?;
        let expected = sha256_hex(&serde_json::to_vec(&envelope.capture)?);
        if envelope.sha256 != expected {
            return Err("artifact SHA-256 mismatch".into());
        }
        validate_off_elevator_body(&envelope.capture)?;
        Ok(Self {
            body: envelope.capture,
            sha256: envelope.sha256,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InspectedPl2303Artifact {
    Field(FinalizedPl2303FieldCapture),
    OffElevator(FinalizedPl2303OffElevatorCapture),
}

#[derive(Deserialize)]
struct ArtifactPurposeProbe {
    capture: ArtifactPurposeBody,
}

#[derive(Deserialize)]
struct ArtifactPurposeBody {
    purpose: String,
}

pub fn parse_and_verify_artifact(bytes: &[u8]) -> Result<InspectedPl2303Artifact, Box<dyn Error>> {
    if bytes.len() > MAX_SERIALIZED_BYTES {
        return Err(format!("serialized capture too large: {} bytes", bytes.len()).into());
    }
    let probe: ArtifactPurposeProbe = serde_json::from_slice(bytes)?;
    match probe.capture.purpose.as_str() {
        FIELD_ARTIFACT_PURPOSE => Ok(InspectedPl2303Artifact::Field(
            FinalizedPl2303FieldCapture::from_json_bytes(bytes)?,
        )),
        OFF_ELEVATOR_ARTIFACT_PURPOSE => Ok(InspectedPl2303Artifact::OffElevator(
            FinalizedPl2303OffElevatorCapture::from_json_bytes(bytes)?,
        )),
        other => Err(format!("unsupported PL2303GT usbfs artifact purpose {other:?}").into()),
    }
}

pub fn read_and_verify_artifact_file(
    path: &Path,
) -> Result<InspectedPl2303Artifact, Box<dyn Error>> {
    // Reject character devices, FIFOs, sockets, and directories via stat(2) before open(2)
    // so offline inspection never opens hardware nodes or blocks on special files.
    let pre_open_meta = std::fs::metadata(path)?;
    if !pre_open_meta.is_file() {
        return Err(format!("artifact input {} must be a regular file", path.display()).into());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(format!("artifact input {} must be a regular file", path.display()).into());
    }
    let mut bytes = Vec::new();
    let max_read = u64::try_from(MAX_SERIALIZED_BYTES + 1).expect("max serialized fits in u64");
    file.take(max_read).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_SERIALIZED_BYTES {
        return Err(format!(
            "artifact exceeds maximum allowed size of {MAX_SERIALIZED_BYTES} bytes"
        )
        .into());
    }
    parse_and_verify_artifact(&bytes)
}

impl InspectedPl2303Artifact {
    pub fn format_inspection_report(&self) -> String {
        match self {
            Self::Field(capture) => {
                let body = capture.body();
                format!(
                    concat!(
                        "integrity_sha256_verified: true\n",
                        "sha256: {}\n",
                        "format_version: {}\n",
                        "origin: {}\n",
                        "purpose: {}\n",
                        "acquisition_layer: {}\n",
                        "assurance: {}\n",
                        "profile: {}\n",
                        "session_id: {}\n",
                        "usb_node: {}\n",
                        "usb_identity: {:04x}:{:04x} bcdDevice={:04x}\n",
                        "topology_verified: {}\n",
                        "interface: {}\n",
                        "bulk_in_endpoint: 0x{:02x}\n",
                        "observed_line_coding: {:?} (9600/8N1 verified={})\n",
                        "line_coding_write_requested: {}\n",
                        "usb_control_out_requested: {}\n",
                        "observed_hxn_flow_control_register_0a: 0x{:02x} (NONE verified={})\n",
                        "flow_control_write_requested: {}\n",
                        "software_rx_only: {}\n",
                        "application_protocol_tx_requested: {}\n",
                        "serial_payload_tx_requested: {}\n",
                        "usb_bulk_out_endpoint_used: {}\n",
                        "modem_control_requested: {}\n",
                        "break_requested: {}\n",
                        "device_reset_requested: {}\n",
                        "endpoint_reset_requested: {}\n",
                        "kernel_usb_stack_side_effect_free: {}\n",
                        "physical_passivity: {}\n",
                        "real_lce_compatibility: {}\n",
                        "requested_duration_seconds: {}\n",
                        "ended_at_micros: {}\n",
                        "entries: {}\n",
                        "raw_bytes: {}\n",
                        "end_reason: {}\n",
                        "transfer_error: {}\n",
                        "outcome: {}"
                    ),
                    capture.sha256(),
                    body.format_version,
                    body.origin,
                    body.purpose,
                    body.acquisition_layer,
                    body.assurance_acknowledgement,
                    body.requested_profile,
                    body.session_id,
                    body.requested_usb_node,
                    body.descriptor.vendor_id,
                    body.descriptor.product_id,
                    body.descriptor.device_version,
                    body.configuration_topology.verified,
                    body.interface_number,
                    body.bulk_in_endpoint,
                    body.observed_line_coding,
                    body.line_coding_verified_9600_8n1,
                    body.line_coding_write_requested,
                    body.usb_control_out_requested,
                    body.observed_hxn_flow_control_register_0a,
                    body.hxn_flow_control_none_verified,
                    body.flow_control_write_requested,
                    body.software_rx_only,
                    body.application_protocol_tx_requested,
                    body.serial_payload_tx_requested,
                    body.usb_bulk_out_endpoint_used,
                    body.modem_control_requested,
                    body.break_requested,
                    body.device_reset_requested,
                    body.endpoint_reset_requested,
                    body.kernel_usb_stack_side_effect_free,
                    body.physical_passivity,
                    body.real_lce_compatibility,
                    body.requested_duration_seconds,
                    body.ended_at_micros,
                    body.entries.len(),
                    body.raw_bytes,
                    body.end_reason,
                    body.transfer_error.as_deref().unwrap_or("none"),
                    body.outcome,
                )
            }
            Self::OffElevator(capture) => {
                let body = capture.body();
                format!(
                    concat!(
                        "integrity_sha256_verified: true\n",
                        "sha256: {}\n",
                        "format_version: {}\n",
                        "origin: OFF_ELEVATOR_ADAPTER_VALIDATION\n",
                        "purpose: {}\n",
                        "context: {}\n",
                        "profile: {}\n",
                        "session_id: {}\n",
                        "usb_node: {}\n",
                        "usb_identity: {:04x}:{:04x} bcdDevice={:04x}\n",
                        "topology_verified: {}\n",
                        "interface: {}\n",
                        "bulk_in_endpoint: 0x{:02x}\n",
                        "line_coding_before: {:?}\n",
                        "line_coding_after: {:?}\n",
                        "line_coding_write_requested: {}\n",
                        "usb_control_out_operations: {:?}\n",
                        "observed_hxn_flow_control_register_0a: 0x{:02x} (NONE verified={})\n",
                        "flow_control_write_requested: {}\n",
                        "application_protocol_tx_requested: {}\n",
                        "serial_payload_tx_requested: {}\n",
                        "usb_bulk_out_endpoint_used: {}\n",
                        "modem_control_requested: {}\n",
                        "break_requested: {}\n",
                        "device_reset_requested: {}\n",
                        "endpoint_reset_requested: {}\n",
                        "physical_passivity: {}\n",
                        "real_lce_compatibility: {}\n",
                        "real_controller_use_authorized: {}\n",
                        "requested_duration_seconds: {}\n",
                        "ended_at_micros: {}\n",
                        "entries: {}\n",
                        "raw_bytes: {}\n",
                        "end_reason: {}\n",
                        "transfer_error: {}\n",
                        "derived_outcome: {}"
                    ),
                    capture.sha256(),
                    body.format_version,
                    body.purpose,
                    body.context_acknowledgement,
                    body.requested_profile,
                    body.session_id,
                    body.requested_usb_node,
                    body.descriptor.vendor_id,
                    body.descriptor.product_id,
                    body.descriptor.device_version,
                    body.configuration_topology.verified,
                    body.interface_number,
                    body.bulk_in_endpoint,
                    body.line_coding_before,
                    body.line_coding_after,
                    body.usb_control_out_adapter_configuration_requested,
                    body.usb_control_out_operations,
                    body.hxn_flow_control_register_0a,
                    body.hxn_flow_control_none_verified,
                    body.flow_control_write_requested,
                    body.application_protocol_tx_requested,
                    body.serial_payload_tx_requested,
                    body.usb_bulk_out_endpoint_used,
                    body.modem_control_requested,
                    body.break_requested,
                    body.device_reset_requested,
                    body.endpoint_reset_requested,
                    body.physical_passivity,
                    body.real_lce_compatibility,
                    body.real_controller_use_authorized,
                    body.requested_duration_seconds,
                    body.ended_at_micros,
                    body.entries.len(),
                    body.raw_bytes,
                    body.end_reason,
                    body.transfer_error.as_deref().unwrap_or("none"),
                    capture.derived_outcome(),
                )
            }
        }
    }
}

pub fn validate_usb_node_path(path: &Path) -> Result<(), String> {
    let text = path
        .to_str()
        .ok_or_else(|| "--usb-node must be valid UTF-8".to_owned())?;
    if text.is_empty() || text.len() > MAX_USB_NODE_BYTES {
        return Err("--usb-node length is out of bounds".to_owned());
    }
    let Some(rest) = text.strip_prefix("/dev/bus/usb/") else {
        return Err(
            "--usb-node must be an explicit absolute /dev/bus/usb/<bus>/<dev> path".to_owned(),
        );
    };
    let mut segments = rest.split('/');
    let (Some(bus), Some(dev), None) = (segments.next(), segments.next(), segments.next()) else {
        return Err(
            "--usb-node must be an explicit absolute /dev/bus/usb/<bus>/<dev> path".to_owned(),
        );
    };
    if bus.is_empty()
        || dev.is_empty()
        || bus.len() > 4
        || dev.len() > 4
        || !bus.bytes().all(|b| b.is_ascii_digit())
        || !dev.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(
            "--usb-node must name numeric /dev/bus/usb/<bus>/<dev> components without traversal"
                .to_owned(),
        );
    }
    Ok(())
}

pub fn sanitize_transfer_error(message: &str) -> String {
    let cleaned: String = message
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return "USB bulk IN transfer error".to_owned();
    }
    if trimmed.len() <= MAX_TRANSFER_ERROR_BYTES {
        return trimmed.to_owned();
    }
    let mut end = MAX_TRANSFER_ERROR_BYTES;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    let prefix = trimmed[..end].trim_end();
    if prefix.is_empty() {
        "USB bulk IN transfer error".to_owned()
    } else {
        prefix.to_owned()
    }
}

pub const fn is_hxn_flow_control_none(register_0a: u8) -> bool {
    register_0a & PL2303_HXN_FLOW_CONTROL_MASK == PL2303_HXN_FLOW_CONTROL_NONE
}

pub fn validate_pl2303gt_topology(
    configuration: &[u8],
) -> Result<Pl2303ConfigurationTopology, Box<dyn Error>> {
    if configuration.len() < 9
        || configuration[0] != 9
        || configuration[1] != 2
        || usize::from(u16::from_le_bytes([configuration[2], configuration[3]]))
            != configuration.len()
    {
        return Err("invalid USB configuration descriptor envelope".into());
    }
    if configuration[4] != 1 {
        return Err(format!(
            "expected one PL2303GT interface, observed {}",
            configuration[4]
        )
        .into());
    }

    let mut offset = 9usize;
    let mut interface_verified = false;
    let mut endpoints = Vec::<(u8, u8, u16, u8)>::new();

    while offset < configuration.len() {
        let length = usize::from(configuration[offset]);
        if length < 2 || offset + length > configuration.len() {
            return Err(
                format!("malformed USB descriptor at configuration offset {offset}").into(),
            );
        }

        match configuration[offset + 1] {
            4 => {
                if length < 9 {
                    return Err("short USB interface descriptor".into());
                }
                let interface_number = configuration[offset + 2];
                let alternate_setting = configuration[offset + 3];
                if interface_verified {
                    return Err(format!(
                        "unexpected extra USB interface descriptor (interface={interface_number}, alt={alternate_setting})"
                    )
                    .into());
                }
                if interface_number != 0 || alternate_setting != 0 {
                    return Err(format!(
                        "unexpected PL2303GT interface/alternate setting ({interface_number}/{alternate_setting})"
                    )
                    .into());
                }
                let endpoint_count = configuration[offset + 4];
                let class = configuration[offset + 5];
                let subclass = configuration[offset + 6];
                let protocol = configuration[offset + 7];
                if endpoint_count != 3 || class != 0xff || subclass != 0 || protocol != 0 {
                    return Err(format!(
                        "unexpected PL2303GT interface 0 descriptor: endpoints={endpoint_count}, class={class:#04x}, subclass={subclass:#04x}, protocol={protocol:#04x}"
                    )
                    .into());
                }
                interface_verified = true;
            }
            5 => {
                if !interface_verified {
                    return Err("unexpected USB endpoint descriptor before interface 0".into());
                }
                if length < 7 {
                    return Err("short USB endpoint descriptor".into());
                }
                endpoints.push((
                    configuration[offset + 2],
                    configuration[offset + 3] & 0x03,
                    u16::from_le_bytes([configuration[offset + 4], configuration[offset + 5]]),
                    configuration[offset + 6],
                ));
            }
            _ => {}
        }

        offset += length;
    }

    if !interface_verified {
        return Err("PL2303GT interface 0 alternate setting 0 was not found".into());
    }

    endpoints.sort_unstable();
    let expected = vec![
        (0x02, 0x02, 64, 0),
        (0x81, 0x03, 10, 1),
        (0x83, 0x02, 64, 0),
    ];
    if endpoints != expected {
        return Err(format!("unexpected PL2303GT endpoint topology: {endpoints:02x?}").into());
    }

    Ok(Pl2303ConfigurationTopology::expected())
}

pub fn micros(value: Duration) -> u64 {
    u64::try_from(value.as_micros()).unwrap_or(u64::MAX)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut text, "{byte:02x}").expect("writing to String cannot fail");
    }
    text
}

fn validate_sha256_hex(value: &str) -> Result<(), Box<dyn Error>> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err("invalid artifact SHA-256 format".into());
    }
    Ok(())
}

struct CommonCaptureView<'a> {
    session_id: &'a str,
    requested_usb_node: &'a str,
    requested_profile: &'a str,
    requested_duration_seconds: u16,
    descriptor: &'a Pl2303DeviceDescriptor,
    topology: &'a Pl2303ConfigurationTopology,
    interface_number: u32,
    bulk_in_endpoint: u32,
    entries: &'a [Pl2303RxEntry],
    raw_bytes: usize,
    ended_at_micros: u64,
    end_reason: Pl2303CaptureEndReason,
    transfer_error: Option<&'a str>,
}

fn validate_common_capture_envelope(view: CommonCaptureView<'_>) -> Result<(), Box<dyn Error>> {
    let CommonCaptureView {
        session_id,
        requested_usb_node,
        requested_profile,
        requested_duration_seconds,
        descriptor,
        topology,
        interface_number,
        bulk_in_endpoint,
        entries,
        raw_bytes,
        ended_at_micros,
        end_reason,
        transfer_error,
    } = view;
    if session_id.is_empty()
        || session_id.len() > MAX_SESSION_ID_BYTES
        || session_id.chars().any(char::is_control)
    {
        return Err("session_id is empty, exceeds bound, or contains control characters".into());
    }
    validate_usb_node_path(Path::new(requested_usb_node))?;
    if requested_profile != HISTORICAL_9600_8N1_PROFILE {
        return Err(format!("unsupported requested_profile {requested_profile:?}").into());
    }
    if requested_duration_seconds == 0 || requested_duration_seconds > MAX_DURATION_SECONDS {
        return Err(
            format!("requested_duration_seconds must be in 1..={MAX_DURATION_SECONDS}").into(),
        );
    }
    descriptor.validate_reviewed_pl2303gt()?;
    topology.validate()?;
    if interface_number != PL2303_INTERFACE {
        return Err(format!("unexpected interface_number {interface_number}").into());
    }
    if bulk_in_endpoint != PL2303_BULK_IN {
        return Err(format!("unexpected bulk_in_endpoint 0x{bulk_in_endpoint:02x}").into());
    }

    if entries.len() > MAX_ENTRIES {
        return Err(format!("entry count {} exceeds {MAX_ENTRIES}", entries.len()).into());
    }
    let duration_limit_micros = u64::from(requested_duration_seconds) * 1_000_000;
    if ended_at_micros > duration_limit_micros {
        return Err("ended_at_micros exceeds requested duration".into());
    }

    let mut previous = 0u64;
    let mut counted = 0usize;
    for entry in entries {
        if entry.bytes.is_empty() || entry.bytes.len() > MAX_ENTRY_BYTES {
            return Err(format!(
                "RX entry byte length {} is outside 1..={MAX_ENTRY_BYTES}",
                entry.bytes.len()
            )
            .into());
        }
        if entry.observed_at_micros < previous {
            return Err("entry timestamps are not monotonic".into());
        }
        if entry.observed_at_micros > ended_at_micros {
            return Err("entry timestamp exceeds ended_at_micros".into());
        }
        previous = entry.observed_at_micros;
        counted = counted
            .checked_add(entry.bytes.len())
            .ok_or("RX byte count overflow")?;
    }
    if counted > MAX_RAW_BYTES {
        return Err(format!("aggregate raw bytes {counted} exceeds {MAX_RAW_BYTES}").into());
    }
    if counted != raw_bytes {
        return Err(format!("raw_bytes {raw_bytes} does not match entry total {counted}").into());
    }

    match end_reason {
        Pl2303CaptureEndReason::DurationElapsed => {
            if ended_at_micros != duration_limit_micros {
                return Err(format!(
                    "DURATION_ELAPSED ended_at_micros={ended_at_micros} must equal {duration_limit_micros}"
                )
                .into());
            }
            if transfer_error.is_some() {
                return Err("DURATION_ELAPSED must not carry transfer_error".into());
            }
        }
        Pl2303CaptureEndReason::TransferError => match transfer_error {
            Some(msg)
                if !msg.is_empty()
                    && msg.len() <= MAX_TRANSFER_ERROR_BYTES
                    && !msg.chars().any(char::is_control) => {}
            _ => {
                return Err(format!(
                    "TRANSFER_ERROR requires a non-empty transfer_error message of at most {MAX_TRANSFER_ERROR_BYTES} bytes without control characters"
                )
                .into());
            }
        },
        Pl2303CaptureEndReason::EntryLimit => {
            if entries.len() != MAX_ENTRIES {
                return Err("ENTRY_LIMIT requires entries.len() == MAX_ENTRIES".into());
            }
            if transfer_error.is_some() {
                return Err("ENTRY_LIMIT must not carry transfer_error".into());
            }
        }
        Pl2303CaptureEndReason::DeviceDisconnected => {
            if transfer_error.is_some() {
                return Err("DEVICE_DISCONNECTED must not carry transfer_error".into());
            }
        }
        Pl2303CaptureEndReason::AggregateByteLimit => {
            if raw_bytes.saturating_add(MAX_ENTRY_BYTES) <= MAX_RAW_BYTES {
                return Err(format!(
                    "AGGREGATE_BYTE_LIMIT requires raw_bytes + {MAX_ENTRY_BYTES} > {MAX_RAW_BYTES}"
                )
                .into());
            }
            if transfer_error.is_some() {
                return Err("AGGREGATE_BYTE_LIMIT must not carry transfer_error".into());
            }
        }
    }

    Ok(())
}

fn validate_field_body(body: &Pl2303FieldCaptureBody) -> Result<(), Box<dyn Error>> {
    if body.format_version != FIELD_ARTIFACT_FORMAT_VERSION {
        return Err(format!(
            "unsupported field capture format_version {}",
            body.format_version
        )
        .into());
    }
    if body.origin != FIELD_ARTIFACT_ORIGIN {
        return Err(format!("unexpected field artifact origin {:?}", body.origin).into());
    }
    if body.purpose != FIELD_ARTIFACT_PURPOSE {
        return Err(format!("unexpected field artifact purpose {:?}", body.purpose).into());
    }
    if body.acquisition_layer != FIELD_ACQUISITION_LAYER {
        return Err(format!("unexpected acquisition_layer {:?}", body.acquisition_layer).into());
    }
    if body.assurance_acknowledgement != FIELD_SOFTWARE_RX_ONLY_ASSURANCE {
        return Err(format!(
            "unexpected assurance_acknowledgement {:?}",
            body.assurance_acknowledgement
        )
        .into());
    }
    if body.usbfs_fd_access != USBFS_FD_ACCESS_VALUE {
        return Err(format!("unexpected usbfs_fd_access {:?}", body.usbfs_fd_access).into());
    }
    if !body.software_rx_only
        || body.application_protocol_tx_requested
        || body.serial_payload_tx_requested
        || body.usb_control_out_requested
        || body.line_coding_write_requested
        || body.flow_control_write_requested
        || body.usb_bulk_out_endpoint_used
        || body.modem_control_requested
        || body.break_requested
        || body.device_reset_requested
        || body.endpoint_reset_requested
        || body.auto_discovery
        || body.baud_scan
        || body.unlock_or_terminal_navigation
    {
        return Err("field capture safety invariant violated in artifact metadata".into());
    }
    if body.kernel_usb_stack_side_effect_free != UNPROVEN_FALSE
        || body.physical_passivity != UNPROVEN_FALSE
        || body.real_lce_compatibility != UNPROVEN
    {
        return Err("field capture assurance claims must remain unproven".into());
    }
    if body.observed_line_coding != PL2303_LINE_9600_8N1 || !body.line_coding_verified_9600_8n1 {
        return Err("field capture requires verified 9600/8N1 observed_line_coding".into());
    }
    if !is_hxn_flow_control_none(body.observed_hxn_flow_control_register_0a)
        || !body.hxn_flow_control_none_verified
    {
        return Err("field capture requires verified HXN NONE flow-control state".into());
    }

    validate_common_capture_envelope(CommonCaptureView {
        session_id: &body.session_id,
        requested_usb_node: &body.requested_usb_node,
        requested_profile: &body.requested_profile,
        requested_duration_seconds: body.requested_duration_seconds,
        descriptor: &body.descriptor,
        topology: &body.configuration_topology,
        interface_number: body.interface_number,
        bulk_in_endpoint: body.bulk_in_endpoint,
        entries: &body.entries,
        raw_bytes: body.raw_bytes,
        ended_at_micros: body.ended_at_micros,
        end_reason: body.end_reason,
        transfer_error: body.transfer_error.as_deref(),
    })?;

    let expected_outcome = Pl2303CaptureOutcome::derive(body.raw_bytes, body.end_reason);
    if body.outcome != expected_outcome {
        return Err(format!(
            "inconsistent field outcome {}: expected {expected_outcome}",
            body.outcome
        )
        .into());
    }

    Ok(())
}

fn validate_off_elevator_body(body: &Pl2303OffElevatorCaptureBody) -> Result<(), Box<dyn Error>> {
    if body.format_version != OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION {
        return Err(format!(
            "unsupported off-elevator capture format_version {}",
            body.format_version
        )
        .into());
    }
    if body.purpose != OFF_ELEVATOR_ARTIFACT_PURPOSE {
        return Err(format!("unexpected off-elevator purpose {:?}", body.purpose).into());
    }
    if body.context_acknowledgement != OFF_ELEVATOR_CONTEXT {
        return Err(format!(
            "unexpected off-elevator context {:?}",
            body.context_acknowledgement
        )
        .into());
    }
    if body.usbfs_fd_access != USBFS_FD_ACCESS_VALUE {
        return Err(format!("unexpected usbfs_fd_access {:?}", body.usbfs_fd_access).into());
    }
    if body.application_protocol_tx_requested
        || body.serial_payload_tx_requested
        || body.usb_bulk_out_endpoint_used
        || body.modem_control_requested
        || body.break_requested
        || body.device_reset_requested
        || body.endpoint_reset_requested
        || body.flow_control_write_requested
        || body.auto_discovery
        || body.baud_scan
        || body.unlock_or_terminal_navigation
        || body.real_controller_use_authorized
    {
        return Err("off-elevator artifact violates safety boundary flags".into());
    }
    if body.physical_passivity != UNPROVEN_FALSE || body.real_lce_compatibility != UNPROVEN {
        return Err("off-elevator artifact assurance claims must remain unproven".into());
    }
    if body.line_coding_after != PL2303_LINE_9600_8N1 {
        return Err("off-elevator artifact line_coding_after must be 9600/8N1".into());
    }
    let expected_changed = body.line_coding_before != PL2303_LINE_9600_8N1;
    if body.usb_control_out_adapter_configuration_requested != expected_changed {
        return Err(
            "off-elevator usb_control_out_adapter_configuration_requested inconsistent with line_coding_before"
                .into(),
        );
    }
    let expected_ops: Vec<String> = if expected_changed {
        vec!["SET_LINE_CODING_9600_8N1".to_owned()]
    } else {
        Vec::new()
    };
    if body.usb_control_out_operations != expected_ops {
        return Err(
            "off-elevator usb_control_out_operations inconsistent with configuration flag".into(),
        );
    }
    if !is_hxn_flow_control_none(body.hxn_flow_control_register_0a)
        || !body.hxn_flow_control_none_verified
    {
        return Err("off-elevator artifact requires verified HXN NONE flow-control state".into());
    }

    validate_common_capture_envelope(CommonCaptureView {
        session_id: &body.session_id,
        requested_usb_node: &body.requested_usb_node,
        requested_profile: &body.requested_profile,
        requested_duration_seconds: body.requested_duration_seconds,
        descriptor: &body.descriptor,
        topology: &body.configuration_topology,
        interface_number: body.interface_number,
        bulk_in_endpoint: body.bulk_in_endpoint,
        entries: &body.entries,
        raw_bytes: body.raw_bytes,
        ended_at_micros: body.ended_at_micros,
        end_reason: body.end_reason,
        transfer_error: body.transfer_error.as_deref(),
    })
}
