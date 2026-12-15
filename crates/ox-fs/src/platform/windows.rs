//! Narrow Windows adapter for querying identity from an already-open file handle.

use std::fs::File;
use std::io;
use std::mem::MaybeUninit;
use std::os::windows::io::AsRawHandle;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
};

/// Returns the volume serial number and 64-bit NTFS file index for `file`.
///
/// Querying the open handle avoids a path-to-handle race between metadata and identity reads.
pub(crate) fn file_identity(file: &File) -> io::Result<(u32, u64)> {
    let mut information = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    let handle = file.as_raw_handle() as HANDLE;

    // SAFETY: `handle` is borrowed from a live `File`, and `information` points to
    // one properly aligned, writable `BY_HANDLE_FILE_INFORMATION`. The Win32
    // call initializes it only on success; failure returns before `assume_init`.
    let succeeded = unsafe { GetFileInformationByHandle(handle, information.as_mut_ptr()) };
    if succeeded == 0 {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: the successful Win32 call initialized the entire structure.
    let information = unsafe { information.assume_init() };
    let file_index =
        ((u64::from(information.nFileIndexHigh)) << 32) | u64::from(information.nFileIndexLow);
    Ok((information.dwVolumeSerialNumber, file_index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use tempfile::tempdir;

    #[test]
    fn distinct_open_files_have_distinct_file_indices() {
        let directory = tempdir().unwrap();
        let first_path = directory.path().join("first.txt");
        let second_path = directory.path().join("second.txt");
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&first_path)
            .unwrap();
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&second_path)
            .unwrap();
        let first = OpenOptions::new().read(true).open(first_path).unwrap();
        let second = OpenOptions::new().read(true).open(second_path).unwrap();

        let first_identity = file_identity(&first).unwrap();
        let second_identity = file_identity(&second).unwrap();
        assert_eq!(first_identity.0, second_identity.0);
        assert_ne!(first_identity.1, second_identity.1);
        assert_eq!(file_identity(&first).unwrap(), first_identity);
    }
}
