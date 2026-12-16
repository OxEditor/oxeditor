//! Narrow Windows adapter for file identity and atomic replacement.

use std::fs::File;
use std::io;
use std::mem::{MaybeUninit, size_of};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};
use std::path::Path;

use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateFileW, DELETE, FILE_ATTRIBUTE_NORMAL, FILE_RENAME_INFO,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileRenameInfo,
    GetFileInformationByHandle, OPEN_EXISTING, ReplaceFileW, SetFileInformationByHandle,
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

/// Atomically replaces `replaced` with `replacement`, or creates `replaced` when absent.
pub(crate) fn persist_temporary(
    replaced: &Path,
    replacement: &Path,
    preserve_permissions: bool,
) -> io::Result<()> {
    match std::fs::symlink_metadata(replaced) {
        Ok(_) if preserve_permissions => replace_file_preserving_permissions(replaced, replacement),
        Ok(_) => replace_file_without_merging(replaced, replacement),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            std::fs::rename(replacement, replaced)
        }
        Err(error) => Err(error),
    }
}

fn replace_file_preserving_permissions(replaced: &Path, replacement: &Path) -> io::Result<()> {
    let replaced = wide(replaced);
    let replacement = wide(replacement);

    // SAFETY: Both paths are NUL-terminated UTF-16 strings that remain alive
    // for the call. The optional backup and reserved pointers are null.
    let succeeded = unsafe {
        ReplaceFileW(
            replaced.as_ptr(),
            replacement.as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if succeeded == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn replace_file_without_merging(replaced: &Path, replacement: &Path) -> io::Result<()> {
    let replaced = wide(replaced);
    let replacement = wide(replacement);

    // SAFETY: The replacement path is NUL-terminated UTF-16 and remains alive.
    // A successful handle is transferred into `File` below for deterministic cleanup.
    let handle = unsafe {
        CreateFileW(
            replacement.as_ptr(),
            DELETE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `handle` is a live handle returned by CreateFileW and is owned here.
    let file = unsafe { File::from_raw_handle(handle as RawHandle) };

    let file_name_len = replaced.len() - 1;
    let buffer_bytes = size_of::<FILE_RENAME_INFO>() + file_name_len * size_of::<u16>();
    let mut storage = vec![0usize; buffer_bytes.div_ceil(size_of::<usize>())];
    let info = storage.as_mut_ptr().cast::<FILE_RENAME_INFO>();

    // SAFETY: `storage` is usize-aligned and large enough for the variable-length
    // FILE_RENAME_INFO. The UTF-16 target, including its terminator, is copied into
    // the inline FileName buffer and remains alive through the API call.
    unsafe {
        (*info).Anonymous.ReplaceIfExists = true;
        (*info).RootDirectory = std::ptr::null_mut();
        (*info).FileNameLength = (file_name_len * size_of::<u16>()) as u32;
        std::ptr::copy_nonoverlapping(
            replaced.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            replaced.len(),
        );
    }

    // SAFETY: `file` is a live handle with DELETE access, and `info` points to the
    // initialized FILE_RENAME_INFO buffer for `buffer_bytes` bytes.
    let succeeded = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle() as HANDLE,
            FileRenameInfo,
            info.cast_const().cast(),
            buffer_bytes as u32,
        )
    };
    if succeeded == 0 {
        let error = io::Error::last_os_error();
        drop(file);
        Err(error)
    } else {
        drop(file);
        Ok(())
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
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
