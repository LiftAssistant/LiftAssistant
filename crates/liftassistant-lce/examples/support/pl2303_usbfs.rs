use std::{
    error::Error,
    fs::{File, OpenOptions, remove_file},
    io::Read,
    mem::size_of,
    os::{
        fd::{AsFd, AsRawFd, BorrowedFd},
        unix::fs::OpenOptionsExt,
    },
    path::{Path, PathBuf},
};

use rustix::fs::{FileType, fstat, major};

use crate::pl2303_usbfs_artifact::{PL2303_BULK_IN, PL2303_INTERFACE, validate_usb_node_path};

pub const LINUX_USB_DEVICE_MAJOR: u32 = 189;

pub const USBDEVFS_CONTROL: libc::c_ulong = ioc_readwrite::<UsbdevfsCtrlTransfer>(b'U', 0);
pub const USBDEVFS_BULK: libc::c_ulong = ioc_readwrite::<UsbdevfsBulkTransfer>(b'U', 2);
pub const USBDEVFS_CLAIMINTERFACE: libc::c_ulong = ioc_read::<libc::c_uint>(b'U', 15);
pub const USBDEVFS_RELEASEINTERFACE: libc::c_ulong = ioc_read::<libc::c_uint>(b'U', 16);

const USB_DIR_IN: u8 = 0x80;

#[repr(C)]
pub struct UsbdevfsCtrlTransfer {
    pub b_request_type: u8,
    pub b_request: u8,
    pub w_value: u16,
    pub w_index: u16,
    pub w_length: u16,
    pub timeout: u32,
    pub data: *mut libc::c_void,
}

#[repr(C)]
pub struct UsbdevfsBulkTransfer {
    pub ep: u32,
    pub len: u32,
    pub timeout: u32,
    pub data: *mut libc::c_void,
}

const fn ioc(direction: u64, type_: u8, number: u8, size: usize) -> libc::c_ulong {
    const NR_SHIFT: u64 = 0;
    const TYPE_SHIFT: u64 = 8;
    const SIZE_SHIFT: u64 = 16;
    const DIR_SHIFT: u64 = 30;
    ((direction << DIR_SHIFT)
        | ((type_ as u64) << TYPE_SHIFT)
        | ((number as u64) << NR_SHIFT)
        | ((size as u64) << SIZE_SHIFT)) as libc::c_ulong
}

const fn ioc_read<T>(type_: u8, number: u8) -> libc::c_ulong {
    ioc(2, type_, number, size_of::<T>())
}

const fn ioc_readwrite<T>(type_: u8, number: u8) -> libc::c_ulong {
    ioc(3, type_, number, size_of::<T>())
}

/// Strictly read-only PL2303GT usbfs transport surface for field capture.
///
/// This trait deliberately exposes NO control-OUT, `SET_LINE_CODING`, bulk-OUT,
/// modem-control (`SET_CONTROL_LINE_STATE`), `SEND_BREAK`, device/endpoint reset,
/// kernel-driver detach, or flow-control write operation.
pub trait Pl2303ReadOnlyUsbfsBackend {
    type ClaimGuard<'a>
    where
        Self: 'a;

    fn read_device_descriptor(&mut self) -> Result<[u8; 18], Box<dyn Error>>;

    fn read_single_configuration(
        &mut self,
        configuration_count: u8,
    ) -> Result<Vec<u8>, Box<dyn Error>>;

    fn claim_interface(&self, interface: u32) -> Result<Self::ClaimGuard<'_>, Box<dyn Error>>;

    fn read_line_coding(&self) -> Result<[u8; 7], Box<dyn Error>>;

    fn read_hxn_flow_control(&self) -> Result<u8, Box<dyn Error>>;

    fn bulk_in_rx(&self, buffer: &mut [u8], timeout_ms: u32) -> std::io::Result<usize>;
}

/// Linux usbfs handle exposing strictly read-only PL2303GT operations.
///
/// The underlying `/dev/bus/usb/*/*` descriptor must be opened read/write because
/// Linux `usbfs` requires write permission for `USBDEVFS_*` ioctls, but this type
/// only ever submits descriptor reads, `USBDEVFS_CLAIMINTERFACE` /
/// `USBDEVFS_RELEASEINTERFACE`, control-IN state reads, and bulk-IN reads on
/// endpoint `0x83`.
pub struct LinuxPl2303ReadOnlyUsbfs {
    file: File,
}

impl LinuxPl2303ReadOnlyUsbfs {
    pub fn open(usb_node: &Path) -> Result<Self, Box<dyn Error>> {
        validate_usb_node_path(usb_node)?;
        let file = open_usbfs_character_device(usb_node)?;
        Ok(Self { file })
    }
}

impl Pl2303ReadOnlyUsbfsBackend for LinuxPl2303ReadOnlyUsbfs {
    type ClaimGuard<'a> = InterfaceClaim<'a>;

    fn read_device_descriptor(&mut self) -> Result<[u8; 18], Box<dyn Error>> {
        read_device_descriptor(&mut self.file)
    }

    fn read_single_configuration(
        &mut self,
        configuration_count: u8,
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        read_single_configuration(&mut self.file, configuration_count)
    }

    fn claim_interface(&self, interface: u32) -> Result<Self::ClaimGuard<'_>, Box<dyn Error>> {
        claim_interface(&self.file, interface)
    }

    fn read_line_coding(&self) -> Result<[u8; 7], Box<dyn Error>> {
        read_pl2303_line_coding(&self.file)
    }

    fn read_hxn_flow_control(&self) -> Result<u8, Box<dyn Error>> {
        read_pl2303_hxn_flow_control(&self.file)
    }

    fn bulk_in_rx(&self, buffer: &mut [u8], timeout_ms: u32) -> std::io::Result<usize> {
        bulk_in_rx(&self.file, buffer, timeout_ms)
    }
}

pub fn open_usbfs_character_device(usb_node: &Path) -> Result<File, Box<dyn Error>> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NOCTTY | libc::O_CLOEXEC)
        .open(usb_node)?;
    let stat = fstat(&file)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::CharacterDevice {
        return Err(format!("USB node {} is not a character device", usb_node.display()).into());
    }
    let observed_major = major(stat.st_rdev);
    if observed_major != LINUX_USB_DEVICE_MAJOR {
        return Err(format!(
            "USB node {} has character-device major {observed_major}; expected Linux usbfs major {LINUX_USB_DEVICE_MAJOR}",
            usb_node.display()
        )
        .into());
    }
    Ok(file)
}

pub fn read_device_descriptor(file: &mut File) -> Result<[u8; 18], Box<dyn Error>> {
    let mut descriptor = [0_u8; 18];
    file.read_exact(&mut descriptor)?;
    if descriptor[0] != 18 || descriptor[1] != 1 {
        return Err(format!(
            "unexpected USB device descriptor header: {:02x?}",
            &descriptor[..2]
        )
        .into());
    }
    Ok(descriptor)
}

pub fn read_single_configuration(
    file: &mut File,
    configuration_count: u8,
) -> Result<Vec<u8>, Box<dyn Error>> {
    if configuration_count != 1 {
        return Err(format!(
            "expected exactly one USB configuration, observed {configuration_count}"
        )
        .into());
    }

    let mut header = [0_u8; 9];
    file.read_exact(&mut header)?;
    if header[0] != 9 || header[1] != 2 {
        return Err(format!(
            "unexpected USB configuration descriptor header: {:02x?}",
            &header[..2]
        )
        .into());
    }

    let total_length = usize::from(u16::from_le_bytes([header[2], header[3]]));
    if !(9..=4096).contains(&total_length) {
        return Err(format!("invalid USB configuration descriptor length {total_length}").into());
    }

    let mut bytes = vec![0_u8; total_length];
    bytes[..header.len()].copy_from_slice(&header);
    file.read_exact(&mut bytes[header.len()..])?;
    Ok(bytes)
}

pub fn claim_interface(file: &File, interface: u32) -> Result<InterfaceClaim<'_>, Box<dyn Error>> {
    let mut claim = interface;
    ioctl_ptr(
        file.as_raw_fd(),
        USBDEVFS_CLAIMINTERFACE,
        (&mut claim as *mut u32).cast(),
    )
    .map_err(|error| {
        format!(
            "cannot claim PL2303GT interface {interface} ({error}); another process may own the interface"
        )
    })?;
    Ok(InterfaceClaim {
        fd: file.as_fd(),
        interface,
    })
}

pub fn read_pl2303_line_coding(file: &File) -> Result<[u8; 7], Box<dyn Error>> {
    let bytes = control_in(file, 0xa1, 0x21, 0, PL2303_INTERFACE as u16, 7)?;
    let array: [u8; 7] = bytes.as_slice().try_into().map_err(|_| {
        format!(
            "PL2303GT GET_LINE_CODING returned {} bytes; expected 7",
            bytes.len()
        )
    })?;
    Ok(array)
}

pub fn read_pl2303_hxn_flow_control(file: &File) -> Result<u8, Box<dyn Error>> {
    let bytes = control_in(file, 0xc0, 0x81, 0x0a, 0, 1)?;
    if bytes.len() != 1 {
        return Err(format!(
            "PL2303GT HXN flow-control read returned {} bytes; expected 1",
            bytes.len()
        )
        .into());
    }
    Ok(bytes[0])
}

pub fn control_in(
    file: &File,
    request_type: u8,
    request: u8,
    value: u16,
    index: u16,
    length: u16,
) -> Result<Vec<u8>, Box<dyn Error>> {
    if request_type & USB_DIR_IN == 0 {
        return Err("refusing non-IN USB control request in read-only usbfs helper".into());
    }
    let mut bytes = vec![0_u8; usize::from(length)];
    let mut transfer = UsbdevfsCtrlTransfer {
        b_request_type: request_type,
        b_request: request,
        w_value: value,
        w_index: index,
        w_length: length,
        timeout: 1000,
        data: bytes.as_mut_ptr().cast(),
    };
    let transferred = ioctl_ptr(
        file.as_raw_fd(),
        USBDEVFS_CONTROL,
        (&mut transfer as *mut UsbdevfsCtrlTransfer).cast(),
    )?;
    let transferred = usize::try_from(transferred)?;
    if transferred > bytes.len() {
        return Err("usbfs control IN returned an impossible length".into());
    }
    bytes.truncate(transferred);
    Ok(bytes)
}

pub fn bulk_in_rx(file: &File, buffer: &mut [u8], timeout_ms: u32) -> std::io::Result<usize> {
    const { assert!(PL2303_BULK_IN & 0x80 != 0) };
    let mut transfer = UsbdevfsBulkTransfer {
        ep: PL2303_BULK_IN,
        len: u32::try_from(buffer.len()).expect("small fixed bulk buffer"),
        timeout: timeout_ms,
        data: buffer.as_mut_ptr().cast(),
    };
    let transferred = ioctl_ptr(
        file.as_raw_fd(),
        USBDEVFS_BULK,
        (&mut transfer as *mut UsbdevfsBulkTransfer).cast(),
    )?;
    let count = usize::try_from(transferred)
        .map_err(|_| std::io::Error::other("negative usbfs bulk length"))?;
    if count > buffer.len() {
        return Err(std::io::Error::other(
            "usbfs bulk IN returned an impossible length",
        ));
    }
    Ok(count)
}

fn ioctl_ptr(
    fd: libc::c_int,
    request: libc::c_ulong,
    argument: *mut libc::c_void,
) -> std::io::Result<libc::c_int> {
    // SAFETY: request numbers and argument layouts mirror linux/usbdevice_fs.h.
    let result = unsafe { libc::ioctl(fd, request, argument) };
    if result < 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(result)
    }
}

pub fn fresh_session_id(prefix: &str) -> Result<String, Box<dyn Error>> {
    let mut random = [0_u8; 16];
    let mut filled = 0;
    while filled < random.len() {
        let count =
            rustix::rand::getrandom(&mut random[filled..], rustix::rand::GetRandomFlags::empty())?;
        if count == 0 {
            return Err("Linux getrandom returned zero bytes".into());
        }
        filled += count;
    }

    let mut hex = String::with_capacity(32);
    for byte in random {
        use std::fmt::Write as _;
        write!(&mut hex, "{byte:02x}").expect("writing to String cannot fail");
    }
    Ok(format!("{prefix}-{hex}"))
}

pub struct InterfaceClaim<'a> {
    fd: BorrowedFd<'a>,
    interface: u32,
}

impl Drop for InterfaceClaim<'_> {
    fn drop(&mut self) {
        let mut interface = self.interface;
        // SAFETY: `self.fd` is a live BorrowedFd<'a> for the open usbfs handle;
        // best-effort release of the claimed interface before the File closes.
        unsafe {
            libc::ioctl(
                self.fd.as_raw_fd(),
                USBDEVFS_RELEASEINTERFACE,
                (&mut interface as *mut u32).cast::<libc::c_void>(),
            );
        }
    }
}

pub struct ReservedOutput {
    path: PathBuf,
    file: Option<File>,
    committed: bool,
}

impl ReservedOutput {
    pub fn create(path: &Path) -> std::io::Result<Self> {
        Ok(Self {
            path: path.to_owned(),
            file: Some(OpenOptions::new().write(true).create_new(true).open(path)?),
            committed: false,
        })
    }

    pub fn file_mut(&mut self) -> &mut File {
        self.file.as_mut().expect("reserved output exists")
    }

    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for ReservedOutput {
    fn drop(&mut self) {
        if self.committed {
            return;
        }

        drop(self.file.take());
        match remove_file(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                eprintln!(
                    "warning: failed to remove incomplete {}: {error}",
                    self.path.display()
                );
            }
        }
    }
}
