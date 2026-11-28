//! Freeing a file's bytes without changing its length ("hole punching"), and measuring how
//! much disk a file really uses. One implementation per platform.

use std::fs::File;
use std::io;
use std::path::Path;

/// Holes are punched in whole multiples of this, from offset 0. NTFS frees sparse files in
/// units of 16 clusters (64 KiB with the default 4 KiB clusters); a partial unit is only
/// zeroed, not freed, so aligning to it frees exactly what is asked.
pub const ALIGN: u64 = 64 * 1024;

/// Prepares `file` (opened for writing) for hole punching: on Windows, marks it sparse.
pub fn prepare(file: &File) -> io::Result<()> {
    imp::prepare(file)
}

/// Frees `len` bytes of `file` from `offset`. The file keeps its length; the range reads as
/// zeros afterwards.
pub fn punch(file: &File, offset: u64, len: u64) -> io::Result<()> {
    if len == 0 {
        return Ok(());
    }
    imp::punch(file, offset, len)
}

/// The disk space `path` really occupies, in bytes (less than its length once holes are
/// punched).
pub fn allocated_size(path: &Path) -> io::Result<u64> {
    imp::allocated_size(path)
}

#[cfg(windows)]
mod imp {
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::ptr;

    // The few kernel32 calls needed, declared here: the `windows-sys` crate links through
    // raw-dylib, which on the GNU toolchain needs `dlltool`, missing from the CI VM.
    // Constants and layout from the Windows SDK (winioctl.h, fileapi.h).
    const FSCTL_SET_SPARSE: u32 = 0x0009_00C4;
    const FSCTL_SET_ZERO_DATA: u32 = 0x0009_80C8;
    const INVALID_FILE_SIZE: u32 = u32::MAX;
    const NO_ERROR: u32 = 0;

    #[repr(C)]
    #[allow(non_snake_case)]
    struct FILE_ZERO_DATA_INFORMATION {
        FileOffset: i64,
        BeyondFinalZero: i64,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn DeviceIoControl(
            device: *mut core::ffi::c_void,
            code: u32,
            input: *const core::ffi::c_void,
            input_size: u32,
            output: *mut core::ffi::c_void,
            output_size: u32,
            returned: *mut u32,
            overlapped: *mut core::ffi::c_void,
        ) -> i32;
        fn GetCompressedFileSizeW(path: *const u16, high: *mut u32) -> u32;
        fn GetLastError() -> u32;
    }

    fn ioctl(file: &File, code: u32, input: *const core::ffi::c_void, size: u32) -> io::Result<()> {
        let mut returned = 0u32;
        // SAFETY: the handle is open for the call's duration; `input` points to `size`
        // readable bytes (or is null with size 0); no output buffer, no overlapped I/O.
        let ok = unsafe {
            DeviceIoControl(
                file.as_raw_handle(),
                code,
                input,
                size,
                ptr::null_mut(),
                0,
                &mut returned,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    pub fn prepare(file: &File) -> io::Result<()> {
        ioctl(file, FSCTL_SET_SPARSE, ptr::null(), 0)
    }

    pub fn punch(file: &File, offset: u64, len: u64) -> io::Result<()> {
        let range = FILE_ZERO_DATA_INFORMATION {
            FileOffset: i64::try_from(offset).map_err(io::Error::other)?,
            BeyondFinalZero: i64::try_from(offset + len).map_err(io::Error::other)?,
        };
        let size = size_of::<FILE_ZERO_DATA_INFORMATION>() as u32;
        ioctl(file, FSCTL_SET_ZERO_DATA, (&raw const range).cast(), size)
    }

    pub fn allocated_size(path: &Path) -> io::Result<u64> {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut high = 0u32;
        // SAFETY: `wide` is a NUL-terminated UTF-16 path; `high` is a valid out pointer.
        let low = unsafe { GetCompressedFileSizeW(wide.as_ptr(), &mut high) };
        // INVALID_FILE_SIZE is also a valid low word; only GetLastError tells them apart.
        if low == INVALID_FILE_SIZE && unsafe { GetLastError() } != NO_ERROR {
            return Err(io::Error::last_os_error());
        }
        Ok((u64::from(high) << 32) | u64::from(low))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::fs::File;
    use std::io;
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::io::AsRawFd;
    use std::path::Path;

    pub fn prepare(_file: &File) -> io::Result<()> {
        Ok(())
    }

    pub fn punch(file: &File, offset: u64, len: u64) -> io::Result<()> {
        let offset = libc::off_t::try_from(offset).map_err(io::Error::other)?;
        let len = libc::off_t::try_from(len).map_err(io::Error::other)?;
        let mode = libc::FALLOC_FL_PUNCH_HOLE | libc::FALLOC_FL_KEEP_SIZE;
        // SAFETY: plain syscall on an open descriptor; no pointers involved.
        if unsafe { libc::fallocate(file.as_raw_fd(), mode, offset, len) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn allocated_size(path: &Path) -> io::Result<u64> {
        // st_blocks counts 512-byte units whatever the filesystem's block size.
        Ok(std::fs::metadata(path)?.blocks() * 512)
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    use std::fs::File;
    use std::io;
    use std::path::Path;

    fn unsupported() -> io::Error {
        io::Error::new(
            io::ErrorKind::Unsupported,
            "hole punching is not supported on this OS yet",
        )
    }

    pub fn prepare(_file: &File) -> io::Result<()> {
        Err(unsupported())
    }

    pub fn punch(_file: &File, _offset: u64, _len: u64) -> io::Result<()> {
        Err(unsupported())
    }

    pub fn allocated_size(_path: &Path) -> io::Result<u64> {
        Err(unsupported())
    }
}
