use std::{
    error::Error,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::{
    pl2303_usbfs::{
        LinuxPl2303ReadOnlyUsbfs, Pl2303ReadOnlyUsbfsBackend, ReservedOutput, fresh_session_id,
    },
    pl2303_usbfs_artifact::{
        FIELD_ACQUISITION_LAYER, FIELD_ARTIFACT_FORMAT_VERSION, FIELD_ARTIFACT_ORIGIN,
        FIELD_ARTIFACT_PURPOSE, FIELD_SOFTWARE_RX_ONLY_ASSURANCE, FinalizedPl2303FieldCapture,
        HISTORICAL_9600_8N1_PROFILE, MAX_DURATION_SECONDS, MAX_ENTRIES, MAX_ENTRY_BYTES,
        MAX_RAW_BYTES, PL2303_BULK_IN, PL2303_INTERFACE, PL2303_LINE_9600_8N1,
        Pl2303CaptureEndReason, Pl2303CaptureOutcome, Pl2303DeviceDescriptor,
        Pl2303FieldCaptureBody, Pl2303RxEntry, UNPROVEN, UNPROVEN_FALSE, USBFS_FD_ACCESS_VALUE,
        is_hxn_flow_control_none, micros, sanitize_transfer_error, validate_pl2303gt_topology,
        validate_usb_node_path,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldRunnerMode {
    Execute,
    PlanOnly,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FieldArgs {
    pub mode: FieldRunnerMode,
    pub usb_node: PathBuf,
    pub output: PathBuf,
    pub duration_seconds: u16,
}

pub fn run_with_arguments(
    arguments: impl IntoIterator<Item = String>,
) -> Result<(), Box<dyn Error>> {
    run_with_backend(
        arguments,
        LinuxPl2303ReadOnlyUsbfs::open,
        || fresh_session_id("r3a-pl2303-field"),
        |args, backend, session_id| {
            acquire_with_backend(args, backend, session_id, || {
                let started = Instant::now();
                move || started.elapsed()
            })
        },
    )
}

pub fn run_with_backend<B, Open, Session, Acquire>(
    arguments: impl IntoIterator<Item = String>,
    open_backend: Open,
    make_session_id: Session,
    acquire_fn: Acquire,
) -> Result<(), Box<dyn Error>>
where
    B: Pl2303ReadOnlyUsbfsBackend,
    Open: FnOnce(&Path) -> Result<B, Box<dyn Error>>,
    Session: FnOnce() -> Result<String, Box<dyn Error>>,
    Acquire:
        FnOnce(&FieldArgs, &mut B, String) -> Result<FinalizedPl2303FieldCapture, Box<dyn Error>>,
{
    let args = parse_args(arguments)?;
    if args.mode == FieldRunnerMode::PlanOnly {
        println!("{}", plan_banner(&args));
        return Ok(());
    }

    println!("{}", execution_banner(&args));
    let mut output = ReservedOutput::create(&args.output)?;
    let session_id = make_session_id()?;
    let mut backend = open_backend(&args.usb_node)?;

    let capture = acquire_fn(&args, &mut backend, session_id)?;
    let encoded = capture.to_json_bytes()?;
    output.file_mut().write_all(&encoded)?;
    output.file_mut().sync_all()?;

    let body = capture.body();
    let output_path = args.output.display().to_string();
    output.commit();
    println!(
        "CAPTURE_COMPLETE outcome={} end_reason={} raw_bytes={} entries={} sha256={} output={output_path}",
        body.outcome,
        body.end_reason,
        body.raw_bytes,
        body.entries.len(),
        capture.sha256(),
    );
    Ok(())
}

pub fn parse_args(
    arguments: impl IntoIterator<Item = String>,
) -> Result<FieldArgs, Box<dyn Error>> {
    let mut mode = FieldRunnerMode::Execute;
    let mut assurance = None;
    let mut profile = None;
    let mut usb_node = None;
    let mut output = None;
    let mut duration_seconds = None;
    let mut it = arguments.into_iter();

    while let Some(argument) = it.next() {
        match argument.as_str() {
            "--plan" => {
                if mode == FieldRunnerMode::PlanOnly {
                    return Err(format!("duplicate argument {argument:?}").into());
                }
                mode = FieldRunnerMode::PlanOnly;
            }
            "--assurance" => {
                assurance = Some(singleton_value(&mut it, &argument, assurance.is_some())?);
            }
            "--profile" => {
                profile = Some(singleton_value(&mut it, &argument, profile.is_some())?);
            }
            "--usb-node" => {
                usb_node = Some(PathBuf::from(singleton_value(
                    &mut it,
                    &argument,
                    usb_node.is_some(),
                )?));
            }
            "--output" => {
                output = Some(PathBuf::from(singleton_value(
                    &mut it,
                    &argument,
                    output.is_some(),
                )?));
            }
            "--duration-seconds" => {
                let raw = singleton_value(&mut it, &argument, duration_seconds.is_some())?;
                duration_seconds = Some(raw.parse::<u16>()?);
            }
            _ => return Err(format!("unsupported argument {argument:?}").into()),
        }
    }

    match assurance.as_deref() {
        Some(FIELD_SOFTWARE_RX_ONLY_ASSURANCE) => {}
        Some(value) => return Err(format!("unsupported --assurance value {value:?}").into()),
        None => {
            return Err(format!("missing --assurance {FIELD_SOFTWARE_RX_ONLY_ASSURANCE}").into());
        }
    }
    match profile.as_deref() {
        Some(HISTORICAL_9600_8N1_PROFILE) => {}
        Some(value) => return Err(format!("unsupported --profile value {value:?}").into()),
        None => return Err(format!("missing --profile {HISTORICAL_9600_8N1_PROFILE}").into()),
    }

    let usb_node = usb_node.ok_or("missing --usb-node")?;
    validate_usb_node_path(&usb_node)?;

    let output = output.ok_or("missing --output")?;
    if output.as_os_str().is_empty() {
        return Err("--output must not be empty".into());
    }

    let duration_seconds = duration_seconds.ok_or("missing --duration-seconds")?;
    if duration_seconds == 0 || duration_seconds > MAX_DURATION_SECONDS {
        return Err(format!("--duration-seconds must be in 1..={MAX_DURATION_SECONDS}").into());
    }

    Ok(FieldArgs {
        mode,
        usb_node,
        output,
        duration_seconds,
    })
}

fn singleton_value(
    arguments: &mut impl Iterator<Item = String>,
    argument: &str,
    already_seen: bool,
) -> Result<String, Box<dyn Error>> {
    if already_seen {
        return Err(format!("duplicate argument {argument:?}").into());
    }
    arguments
        .next()
        .ok_or_else(|| format!("missing value for {argument}").into())
}

pub fn plan_banner(args: &FieldArgs) -> String {
    format!(
        concat!(
            "mode: PLAN_ONLY\n",
            "origin: {origin}\n",
            "purpose: {purpose}\n",
            "usb_node: {usb_node}\n",
            "output: {output}\n",
            "duration: {duration}s\n",
            "profile: {profile}\n",
            "assurance: {assurance}\n",
            "USBFS_FD_ACCESS={fd_access}\n",
            "SOFTWARE_RX_ONLY=true\n",
            "APPLICATION_PROTOCOL_TX_REQUESTED=false\n",
            "SERIAL_PAYLOAD_TX_REQUESTED=false\n",
            "USB_CONTROL_OUT_REQUESTED=false\n",
            "LINE_CODING_WRITE_ALLOWED=false\n",
            "FLOW_CONTROL_WRITE_ALLOWED=false\n",
            "USB_BULK_OUT_ENDPOINT_USED=false\n",
            "USB_CONFIGURATION_TOPOLOGY_REQUIRED=interface0:0x81-int,0x02-bulk-out-present-unused,0x83-bulk-in\n",
            "MODEM_CONTROL_REQUESTED=false\n",
            "BREAK_REQUESTED=false\n",
            "DEVICE_RESET_REQUESTED=false\n",
            "ENDPOINT_RESET_REQUESTED=false\n",
            "AUTO_DISCOVERY=false\n",
            "BAUD_SCAN=false\n",
            "UNLOCK_OR_TERMINAL_NAVIGATION=false\n",
            "ACTIVE_FALLBACK_AFTER_SILENCE=false\n",
            "KERNEL_USB_STACK_SIDE_EFFECT_FREE={unproven_false}\n",
            "PHYSICALLY_PASSIVE={unproven_false}\n",
            "REAL_LCE_COMPATIBLE={unproven}\n",
            "SOFTWARE_AUTHORIZES_FIELD_SESSION=false\n",
            "real_hardware_opened: false\n",
            "session_id_generated: false\n",
            "artifact_created: false"
        ),
        origin = FIELD_ARTIFACT_ORIGIN,
        purpose = FIELD_ARTIFACT_PURPOSE,
        usb_node = args.usb_node.display(),
        output = args.output.display(),
        duration = args.duration_seconds,
        profile = HISTORICAL_9600_8N1_PROFILE,
        assurance = FIELD_SOFTWARE_RX_ONLY_ASSURANCE,
        fd_access = USBFS_FD_ACCESS_VALUE,
        unproven_false = UNPROVEN_FALSE,
        unproven = UNPROVEN,
    )
}

pub fn execution_banner(args: &FieldArgs) -> String {
    format!(
        concat!(
            "mode: EXECUTE\n",
            "origin: {origin}\n",
            "purpose: {purpose}\n",
            "usb_node: {usb_node}\n",
            "output: {output}\n",
            "duration: {duration}s\n",
            "profile: {profile}\n",
            "assurance: {assurance}\n",
            "USBFS_FD_ACCESS={fd_access}\n",
            "SOFTWARE_RX_ONLY=true\n",
            "APPLICATION_PROTOCOL_TX_REQUESTED=false\n",
            "SERIAL_PAYLOAD_TX_REQUESTED=false\n",
            "USB_CONTROL_OUT_REQUESTED=false\n",
            "LINE_CODING_WRITE_ALLOWED=false\n",
            "FLOW_CONTROL_WRITE_ALLOWED=false\n",
            "USB_BULK_OUT_ENDPOINT_USED=false\n",
            "USB_CONFIGURATION_TOPOLOGY_REQUIRED=interface0:0x81-int,0x02-bulk-out-present-unused,0x83-bulk-in\n",
            "MODEM_CONTROL_REQUESTED=false\n",
            "BREAK_REQUESTED=false\n",
            "DEVICE_RESET_REQUESTED=false\n",
            "ENDPOINT_RESET_REQUESTED=false\n",
            "AUTO_DISCOVERY=false\n",
            "BAUD_SCAN=false\n",
            "UNLOCK_OR_TERMINAL_NAVIGATION=false\n",
            "ACTIVE_FALLBACK_AFTER_SILENCE=false\n",
            "KERNEL_USB_STACK_SIDE_EFFECT_FREE={unproven_false}\n",
            "PHYSICALLY_PASSIVE={unproven_false}\n",
            "REAL_LCE_COMPATIBLE={unproven}\n",
            "SOFTWARE_AUTHORIZES_FIELD_SESSION=false\n",
            "real_hardware_open_requested: true"
        ),
        origin = FIELD_ARTIFACT_ORIGIN,
        purpose = FIELD_ARTIFACT_PURPOSE,
        usb_node = args.usb_node.display(),
        output = args.output.display(),
        duration = args.duration_seconds,
        profile = HISTORICAL_9600_8N1_PROFILE,
        assurance = FIELD_SOFTWARE_RX_ONLY_ASSURANCE,
        fd_access = USBFS_FD_ACCESS_VALUE,
        unproven_false = UNPROVEN_FALSE,
        unproven = UNPROVEN,
    )
}

pub fn acquire_with_backend<B, StartClock, Clock>(
    args: &FieldArgs,
    backend: &mut B,
    session_id: String,
    start_clock: StartClock,
) -> Result<FinalizedPl2303FieldCapture, Box<dyn Error>>
where
    B: Pl2303ReadOnlyUsbfsBackend,
    StartClock: FnOnce() -> Clock,
    Clock: FnMut() -> Duration,
{
    let raw_descriptor = backend.read_device_descriptor()?;
    let descriptor = Pl2303DeviceDescriptor::from_raw(&raw_descriptor)?;
    descriptor.validate_reviewed_pl2303gt()?;

    let configuration = backend.read_single_configuration(raw_descriptor[17])?;
    let topology = validate_pl2303gt_topology(&configuration)?;

    let _claim_guard = backend.claim_interface(PL2303_INTERFACE)?;

    // Field policy: strictly read-only line-coding verification; NEVER issue SET_LINE_CODING.
    let observed_line_coding = backend.read_line_coding()?;
    if observed_line_coding != PL2303_LINE_9600_8N1 {
        return Err(format!(
            "PL2303GT line coding is not already 9600/8N1: {observed_line_coding:02x?}; field policy refuses SET_LINE_CODING"
        )
        .into());
    }

    // Field policy: strictly read-only HXN flow-control verification; NEVER write flow control.
    let observed_flow = backend.read_hxn_flow_control()?;
    if !is_hxn_flow_control_none(observed_flow) {
        return Err(format!(
            "PL2303GT HXN flow-control register 0x0a is not already NONE: 0x{observed_flow:02x}; field policy refuses modification"
        )
        .into());
    }

    // Start the bounded duration clock and report CAPTURE_STARTED only after all
    // preflight identity, topology, claim, line-coding, and flow-control checks pass.
    let mut elapsed_fn = start_clock();
    println!(
        "CAPTURE_STARTED duration={}s bulk_in=0x{PL2303_BULK_IN:02x} software_rx_only=true usb_control_out=false serial_payload_tx=false",
        args.duration_seconds
    );

    let requested = Duration::from_secs(u64::from(args.duration_seconds));
    let mut entries = Vec::<Pl2303RxEntry>::new();
    let mut raw_bytes = 0usize;
    let mut last_observed_micros = 0u64;
    let mut end_reason = Pl2303CaptureEndReason::DurationElapsed;
    let mut transfer_error: Option<String> = None;

    loop {
        let elapsed = elapsed_fn();
        if elapsed >= requested {
            break;
        }

        let remaining = requested - elapsed;
        let timeout_ms = remaining
            .min(Duration::from_millis(250))
            .as_millis()
            .clamp(1, u128::from(u32::MAX)) as u32;
        let mut buffer = [0_u8; MAX_ENTRY_BYTES];

        match backend.bulk_in_rx(&mut buffer, timeout_ms) {
            Ok(0) => continue,
            Ok(read) => {
                if read > buffer.len() {
                    end_reason = Pl2303CaptureEndReason::TransferError;
                    transfer_error = Some(sanitize_transfer_error(&format!(
                        "bulk IN returned {read} bytes exceeding {} byte buffer",
                        buffer.len()
                    )));
                    break;
                }
                if entries.len() >= MAX_ENTRIES {
                    end_reason = Pl2303CaptureEndReason::EntryLimit;
                    break;
                }
                let next = raw_bytes
                    .checked_add(read)
                    .ok_or("RX byte count overflow")?;
                if next > MAX_RAW_BYTES {
                    end_reason = Pl2303CaptureEndReason::AggregateByteLimit;
                    break;
                }
                let observed = micros(elapsed_fn().min(requested)).max(last_observed_micros);
                last_observed_micros = observed;
                raw_bytes = next;
                entries.push(Pl2303RxEntry {
                    bytes: buffer[..read].to_vec(),
                    observed_at_micros: observed,
                });
            }
            Err(error)
                if matches!(
                    error.raw_os_error(),
                    Some(libc::ETIMEDOUT) | Some(libc::EINTR)
                ) => {}
            Err(error) if error.raw_os_error() == Some(libc::ENODEV) => {
                end_reason = Pl2303CaptureEndReason::DeviceDisconnected;
                break;
            }
            Err(error) => {
                end_reason = Pl2303CaptureEndReason::TransferError;
                transfer_error = Some(sanitize_transfer_error(&error.to_string()));
                break;
            }
        }
    }

    let ended_at_micros = if end_reason == Pl2303CaptureEndReason::DurationElapsed {
        micros(requested)
    } else {
        micros(elapsed_fn().min(requested)).max(last_observed_micros)
    };
    let outcome = Pl2303CaptureOutcome::derive(raw_bytes, end_reason);

    FinalizedPl2303FieldCapture::finalize(Pl2303FieldCaptureBody {
        acquisition_layer: FIELD_ACQUISITION_LAYER.to_owned(),
        application_protocol_tx_requested: false,
        assurance_acknowledgement: FIELD_SOFTWARE_RX_ONLY_ASSURANCE.to_owned(),
        auto_discovery: false,
        baud_scan: false,
        break_requested: false,
        bulk_in_endpoint: PL2303_BULK_IN,
        configuration_topology: topology,
        descriptor,
        device_reset_requested: false,
        end_reason,
        ended_at_micros,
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
        observed_hxn_flow_control_register_0a: observed_flow,
        observed_line_coding,
        origin: FIELD_ARTIFACT_ORIGIN.to_owned(),
        outcome,
        physical_passivity: UNPROVEN_FALSE.to_owned(),
        purpose: FIELD_ARTIFACT_PURPOSE.to_owned(),
        raw_bytes,
        real_lce_compatibility: UNPROVEN.to_owned(),
        requested_duration_seconds: args.duration_seconds,
        requested_profile: HISTORICAL_9600_8N1_PROFILE.to_owned(),
        requested_usb_node: args.usb_node.to_string_lossy().into_owned(),
        serial_payload_tx_requested: false,
        session_id,
        software_rx_only: true,
        transfer_error,
        unlock_or_terminal_navigation: false,
        usb_bulk_out_endpoint_used: false,
        usb_control_out_requested: false,
        usbfs_fd_access: USBFS_FD_ACCESS_VALUE.to_owned(),
    })
}
