#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/pl2303_usbfs_artifact.rs"]
mod pl2303_usbfs_artifact;

#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "support/pl2303_usbfs.rs"]
mod pl2303_usbfs;

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("lce_pl2303_usb_rx_capture is available only on Linux");
    std::process::exit(1);
}

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    linux::main()
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        env,
        error::Error,
        fs::File,
        io::Write,
        os::fd::AsRawFd,
        path::PathBuf,
        process::ExitCode,
        time::{Duration, Instant},
    };

    use crate::{
        pl2303_usbfs::{
            ReservedOutput, USBDEVFS_CONTROL, UsbdevfsCtrlTransfer, bulk_in_rx, claim_interface,
            fresh_session_id, open_usbfs_character_device, read_device_descriptor,
            read_pl2303_hxn_flow_control, read_pl2303_line_coding, read_single_configuration,
        },
        pl2303_usbfs_artifact::{
            FinalizedPl2303OffElevatorCapture, HISTORICAL_9600_8N1_PROFILE, MAX_DURATION_SECONDS,
            MAX_ENTRIES, MAX_ENTRY_BYTES, MAX_RAW_BYTES, OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION,
            OFF_ELEVATOR_ARTIFACT_PURPOSE, OFF_ELEVATOR_CONTEXT, PL2303_BULK_IN, PL2303_INTERFACE,
            PL2303_LINE_9600_8N1, Pl2303CaptureEndReason, Pl2303DeviceDescriptor,
            Pl2303OffElevatorCaptureBody, Pl2303RxEntry, UNPROVEN, UNPROVEN_FALSE,
            USBFS_FD_ACCESS_VALUE, is_hxn_flow_control_none, micros, sanitize_transfer_error,
            validate_pl2303gt_topology, validate_usb_node_path,
        },
    };

    const ASSURANCE: &str = "pl2303-serial-payload-rx-only";
    const CONTEXT: &str = OFF_ELEVATOR_CONTEXT;
    const PROFILE: &str = HISTORICAL_9600_8N1_PROFILE;

    #[derive(Debug)]
    struct Args {
        plan: bool,
        usb_node: PathBuf,
        output: PathBuf,
        duration_seconds: u16,
    }

    pub(super) fn main() -> ExitCode {
        match run(env::args().skip(1)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("LCE PL2303GT raw-USB RX capture failed: {error}");
                ExitCode::FAILURE
            }
        }
    }

    fn run(arguments: impl IntoIterator<Item = String>) -> Result<(), Box<dyn Error>> {
        let args = parse_args(arguments)?;
        println!("{}", banner(&args, args.plan));

        if args.plan {
            return Ok(());
        }

        let mut output = ReservedOutput::create(&args.output)?;
        println!(
            "CAPTURE_STARTED duration={}s bulk_in=0x{PL2303_BULK_IN:02x} serial_payload_tx=false",
            args.duration_seconds
        );
        let capture = FinalizedPl2303OffElevatorCapture::finalize(acquire(&args)?)?;
        let encoded = capture.to_json_bytes()?;

        output.file_mut().write_all(&encoded)?;
        output.file_mut().sync_all()?;

        let end_reason = capture.body().end_reason;
        let raw_bytes = capture.body().raw_bytes;
        let output_path = args.output.display().to_string();

        output.commit();
        println!(
            "CAPTURE_COMPLETE end_reason={end_reason} raw_bytes={raw_bytes} output={output_path}"
        );
        Ok(())
    }

    fn parse_args(arguments: impl IntoIterator<Item = String>) -> Result<Args, Box<dyn Error>> {
        let mut plan = false;
        let mut assurance = None;
        let mut profile = None;
        let mut context = None;
        let mut usb_node = None;
        let mut output = None;
        let mut duration_seconds = None;
        let mut it = arguments.into_iter();

        while let Some(argument) = it.next() {
            if argument == "--plan" {
                if plan {
                    return Err("duplicate --plan".into());
                }
                plan = true;
                continue;
            }

            let slot = match argument.as_str() {
                "--assurance" => &mut assurance,
                "--profile" => &mut profile,
                "--context" => &mut context,
                "--usb-node" => &mut usb_node,
                "--output" => &mut output,
                "--duration-seconds" => &mut duration_seconds,
                _ => return Err(format!("unsupported argument {argument:?}").into()),
            };
            if slot.is_some() {
                return Err(format!("duplicate argument {argument:?}").into());
            }
            *slot = Some(
                it.next()
                    .ok_or_else(|| format!("missing value for {argument}"))?,
            );
        }

        if assurance.as_deref() != Some(ASSURANCE) {
            return Err(format!("--assurance must be {ASSURANCE}").into());
        }
        if profile.as_deref() != Some(PROFILE) {
            return Err(format!("--profile must be {PROFILE}").into());
        }
        if context.as_deref() != Some(CONTEXT) {
            return Err(format!("--context must be {CONTEXT}").into());
        }

        let usb_node = PathBuf::from(usb_node.ok_or("missing --usb-node")?);
        validate_usb_node_path(&usb_node)?;

        let output = PathBuf::from(output.ok_or("missing --output")?);
        if output.as_os_str().is_empty() {
            return Err("--output must not be empty".into());
        }
        let duration_seconds = duration_seconds
            .ok_or("missing --duration-seconds")?
            .parse::<u16>()?;
        if duration_seconds == 0 || duration_seconds > MAX_DURATION_SECONDS {
            return Err(format!("--duration-seconds must be in 1..={MAX_DURATION_SECONDS}").into());
        }

        Ok(Args {
            plan,
            usb_node,
            output,
            duration_seconds,
        })
    }

    fn banner(args: &Args, plan: bool) -> String {
        format!(
            "mode: {}\ncontext: {CONTEXT}\nusb_node: {}\noutput: {}\nduration: {}s\nprofile: {PROFILE}\nassurance: {ASSURANCE}\nUSBFS_FD_ACCESS={USBFS_FD_ACCESS_VALUE}\nAPPLICATION_PROTOCOL_TX_REQUESTED=false\nSERIAL_PAYLOAD_TX_REQUESTED=false\nUSB_CONTROL_OUT_ADAPTER_CONFIGURATION=9600_8N1_ONLY_IF_NEEDED\nUSB_BULK_OUT_ENDPOINT_USED=false\nUSB_CONFIGURATION_TOPOLOGY_REQUIRED=interface0:0x81-int,0x02-bulk-out-present-unused,0x83-bulk-in\nMODEM_CONTROL_REQUESTED=false\nBREAK_REQUESTED=false\nDEVICE_RESET_REQUESTED=false\nENDPOINT_RESET_REQUESTED=false\nFLOW_CONTROL_WRITE_REQUESTED=false\nAUTO_DISCOVERY=false\nBAUD_SCAN=false\nUNLOCK_OR_TERMINAL_NAVIGATION=false\nPHYSICALLY_PASSIVE={UNPROVEN_FALSE}\nREAL_LCE_COMPATIBLE={UNPROVEN}\nREAL_CONTROLLER_USE_AUTHORIZED=false\nreal_hardware_opened: {}",
            if plan { "PLAN_ONLY" } else { "EXECUTE" },
            args.usb_node.display(),
            args.output.display(),
            args.duration_seconds,
            !plan,
        )
    }

    fn acquire(args: &Args) -> Result<Pl2303OffElevatorCaptureBody, Box<dyn Error>> {
        let mut file = open_usbfs_character_device(&args.usb_node)?;

        let raw_descriptor = read_device_descriptor(&mut file)?;
        let descriptor = Pl2303DeviceDescriptor::from_raw(&raw_descriptor)?;
        descriptor.validate_reviewed_pl2303gt()?;

        let configuration = read_single_configuration(&mut file, raw_descriptor[17])?;
        let topology = validate_pl2303gt_topology(&configuration)?;

        let _claim_guard = claim_interface(&file, PL2303_INTERFACE)?;

        let line_before = read_pl2303_line_coding(&file)?;
        let line_changed = line_before != PL2303_LINE_9600_8N1;
        if line_changed {
            set_line_coding_9600_8n1(&file)?;
        }

        let line_after = read_pl2303_line_coding(&file)?;
        if line_after != PL2303_LINE_9600_8N1 {
            return Err(format!("9600/8N1 readback mismatch: {line_after:02x?}").into());
        }

        let flow = read_pl2303_hxn_flow_control(&file)?;
        if !is_hxn_flow_control_none(flow) {
            return Err(format!(
                "HXN flow-control register is not already NONE: 0x{flow:02x}; refusing to modify it"
            )
            .into());
        }

        let requested = Duration::from_secs(u64::from(args.duration_seconds));
        let started = Instant::now();
        let mut entries = Vec::<Pl2303RxEntry>::new();
        let mut raw_bytes = 0usize;
        let mut last_observed_micros = 0u64;
        let mut end_reason = Pl2303CaptureEndReason::DurationElapsed;
        let mut transfer_error: Option<String> = None;

        loop {
            let elapsed = started.elapsed();
            if elapsed >= requested {
                break;
            }

            let remaining = requested - elapsed;
            let timeout_ms = remaining
                .min(Duration::from_millis(250))
                .as_millis()
                .clamp(1, u128::from(u32::MAX)) as u32;
            let mut buffer = [0_u8; MAX_ENTRY_BYTES];

            match bulk_in_rx(&file, &mut buffer, timeout_ms) {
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
                    let observed =
                        micros(started.elapsed().min(requested)).max(last_observed_micros);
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
            micros(started.elapsed().min(requested)).max(last_observed_micros)
        };

        Ok(Pl2303OffElevatorCaptureBody {
            application_protocol_tx_requested: false,
            auto_discovery: false,
            baud_scan: false,
            break_requested: false,
            bulk_in_endpoint: PL2303_BULK_IN,
            configuration_topology: topology,
            context_acknowledgement: CONTEXT.to_owned(),
            descriptor,
            device_reset_requested: false,
            end_reason,
            ended_at_micros,
            endpoint_reset_requested: false,
            entries,
            flow_control_write_requested: false,
            format_version: OFF_ELEVATOR_ARTIFACT_FORMAT_VERSION,
            hxn_flow_control_none_verified: true,
            hxn_flow_control_register_0a: flow,
            interface_number: PL2303_INTERFACE,
            line_coding_after: line_after,
            line_coding_before: line_before,
            modem_control_requested: false,
            physical_passivity: UNPROVEN_FALSE.to_owned(),
            purpose: OFF_ELEVATOR_ARTIFACT_PURPOSE.to_owned(),
            raw_bytes,
            real_controller_use_authorized: false,
            real_lce_compatibility: UNPROVEN.to_owned(),
            requested_duration_seconds: args.duration_seconds,
            requested_profile: PROFILE.to_owned(),
            requested_usb_node: args.usb_node.to_string_lossy().into_owned(),
            serial_payload_tx_requested: false,
            session_id: fresh_session_id("r3a-pl2303-usb")?,
            transfer_error,
            unlock_or_terminal_navigation: false,
            usb_bulk_out_endpoint_used: false,
            usb_control_out_adapter_configuration_requested: line_changed,
            usb_control_out_operations: if line_changed {
                vec!["SET_LINE_CODING_9600_8N1".to_owned()]
            } else {
                Vec::new()
            },
            usbfs_fd_access: USBFS_FD_ACCESS_VALUE.to_owned(),
        })
    }

    /// Off-elevator adapter validation ONLY: conditionally configures 9600/8N1 when
    /// initial readback does not match. Deliberately absent from shared usbfs helpers
    /// and from the field capture binary.
    fn set_line_coding_9600_8n1(file: &File) -> Result<(), Box<dyn Error>> {
        let length = u16::try_from(PL2303_LINE_9600_8N1.len())?;
        let mut transfer = UsbdevfsCtrlTransfer {
            b_request_type: 0x21,
            b_request: 0x20,
            w_value: 0,
            w_index: PL2303_INTERFACE as u16,
            w_length: length,
            timeout: 1000,
            data: PL2303_LINE_9600_8N1.as_ptr().cast_mut().cast(),
        };
        // SAFETY: USBDEVFS_CONTROL and UsbdevfsCtrlTransfer mirror linux/usbdevice_fs.h.
        let transferred = unsafe {
            libc::ioctl(
                file.as_raw_fd(),
                USBDEVFS_CONTROL,
                (&mut transfer as *mut UsbdevfsCtrlTransfer).cast::<libc::c_void>(),
            )
        };
        if transferred < 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        if transferred != libc::c_int::from(length) {
            return Err(format!(
                "usbfs SET_LINE_CODING transferred {transferred} bytes; expected {length}"
            )
            .into());
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use std::mem::size_of;

        use crate::pl2303_usbfs::{
            USBDEVFS_BULK, USBDEVFS_CLAIMINTERFACE, USBDEVFS_RELEASEINTERFACE, UsbdevfsBulkTransfer,
        };

        use super::*;

        fn valid_args() -> Vec<String> {
            [
                "--assurance",
                ASSURANCE,
                "--profile",
                PROFILE,
                "--context",
                CONTEXT,
                "--usb-node",
                "/dev/bus/usb/001/002",
                "--output",
                "/tmp/lce-pl2303-usb.json",
                "--duration-seconds",
                "1",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect()
        }

        #[test]
        fn ioctl_numbers_match_linux_64_bit_usbfs_abi() {
            assert_eq!(size_of::<UsbdevfsCtrlTransfer>(), 24);
            assert_eq!(size_of::<UsbdevfsBulkTransfer>(), 24);
            assert_eq!(USBDEVFS_CONTROL, 0xc018_5500);
            assert_eq!(USBDEVFS_BULK, 0xc018_5502);
            assert_eq!(USBDEVFS_CLAIMINTERFACE, 0x8004_550f);
            assert_eq!(USBDEVFS_RELEASEINTERFACE, 0x8004_5510);
        }

        #[test]
        fn plan_exposes_the_exact_non_field_assurance_boundary() {
            let mut values = valid_args();
            values.push("--plan".into());
            let parsed = parse_args(values).unwrap();
            let text = banner(&parsed, true);

            for expected in [
                "SERIAL_PAYLOAD_TX_REQUESTED=false",
                "USB_BULK_OUT_ENDPOINT_USED=false",
                "MODEM_CONTROL_REQUESTED=false",
                "DEVICE_RESET_REQUESTED=false",
                "FLOW_CONTROL_WRITE_REQUESTED=false",
                "REAL_CONTROLLER_USE_AUTHORIZED=false",
                "real_hardware_opened: false",
            ] {
                assert!(text.contains(expected));
            }
        }

        #[test]
        fn topology_validation_accepts_the_observed_pl2303gt_layout() {
            let configuration = [
                9, 2, 39, 0, 1, 1, 0, 0xa0, 50, 9, 4, 0, 0, 3, 0xff, 0, 0, 0, 7, 5, 0x81, 3, 10, 0,
                1, 7, 5, 0x02, 2, 64, 0, 0, 7, 5, 0x83, 2, 64, 0, 0,
            ];
            let topology = validate_pl2303gt_topology(&configuration).unwrap();
            assert!(topology.verified);
            assert_eq!(topology.endpoints[2].address, 0x83);
        }

        #[test]
        fn topology_validation_fails_closed_on_endpoint_drift() {
            let mut configuration = [
                9, 2, 39, 0, 1, 1, 0, 0xa0, 50, 9, 4, 0, 0, 3, 0xff, 0, 0, 0, 7, 5, 0x81, 3, 10, 0,
                1, 7, 5, 0x02, 2, 64, 0, 0, 7, 5, 0x83, 2, 64, 0, 0,
            ];
            configuration[34] = 0x84;
            assert!(validate_pl2303gt_topology(&configuration).is_err());
        }

        #[test]
        fn parser_rejects_non_usbfs_paths_and_duplicates() {
            let mut wrong_path = valid_args();
            let index = wrong_path
                .iter()
                .position(|value| value == "--usb-node")
                .unwrap()
                + 1;
            wrong_path[index] = "/dev/ttyUSB0".into();
            assert!(parse_args(wrong_path).is_err());

            let mut duplicate = valid_args();
            duplicate.extend(["--profile".into(), PROFILE.into()]);
            assert!(parse_args(duplicate).is_err());
        }
    }
}
