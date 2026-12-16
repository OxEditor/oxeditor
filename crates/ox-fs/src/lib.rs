#![deny(unsafe_code)]

// Unsafe code is permitted only in this narrow, reviewed Windows platform adapter.
#[cfg(windows)]
#[allow(unsafe_code)]
mod platform;

use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Seek};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;
#[cfg(not(any(unix, windows)))]
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use ox_core::{Document, DocumentError, DocumentSource};
use tempfile::NamedTempFile;

/// Identity and content metadata used to detect changes to a file on disk.
///
/// The platform file identity distinguishes files even when paths are reused. Length and
/// modification time additionally detect in-place edits to the same file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileIdentity {
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(windows)]
    volume_serial_number: u32,
    #[cfg(windows)]
    file_index: u64,
    #[cfg(not(any(unix, windows)))]
    path: PathBuf,
    len: u64,
    modified: SystemTime,
}

impl FileIdentity {
    /// Reads the identity of the file currently at `path`, following symbolic links.
    pub fn from_path(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        Self::from_file(&File::open(path)?, path)
    }

    fn from_file(file: &File, _path: &Path) -> io::Result<Self> {
        let metadata = file.metadata()?;
        #[cfg(windows)]
        let (volume_serial_number, file_index) = platform::windows::file_identity(file)?;
        Ok(Self {
            #[cfg(unix)]
            device: metadata.dev(),
            #[cfg(unix)]
            inode: metadata.ino(),
            #[cfg(windows)]
            volume_serial_number,
            #[cfg(windows)]
            file_index,
            #[cfg(not(any(unix, windows)))]
            path: _path.to_path_buf(),
            len: metadata.len(),
            modified: metadata.modified()?,
        })
    }

    /// Stable, process-independent encoding suitable for a document origin fingerprint.
    pub fn fingerprint(&self) -> String {
        use std::fmt::Write as _;

        let mut fingerprint = String::new();
        #[cfg(unix)]
        let _ = write!(
            fingerprint,
            "unix-device={};unix-inode={};",
            self.device, self.inode
        );
        #[cfg(windows)]
        let _ = write!(
            fingerprint,
            "windows-volume={};windows-file-index={};",
            self.volume_serial_number, self.file_index
        );
        #[cfg(not(any(unix, windows)))]
        let _ = write!(fingerprint, "path={:?};", self.path);
        let modified = match self.modified.duration_since(UNIX_EPOCH) {
            Ok(duration) => (true, duration.as_secs(), duration.subsec_nanos()),
            Err(error) => {
                let duration = error.duration();
                (false, duration.as_secs(), duration.subsec_nanos())
            }
        };
        let _ = write!(
            fingerprint,
            "len={};mtime-pre-epoch={};mtime={}.{:09};",
            self.len, modified.0, modified.1, modified.2
        );
        fingerprint
    }
}

/// Returns the identity of the file currently at `path`.
pub fn current_identity(path: impl AsRef<Path>) -> io::Result<FileIdentity> {
    FileIdentity::from_path(path)
}

const UTF8_VALIDATION_CHUNK: usize = 64 * 1024;

fn invalid_utf8(path: &Path, offset: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "document {} is not valid UTF-8 at byte offset {offset}",
            path.display()
        ),
    )
}

/// Validates incrementally, retaining at most the final incomplete code point.
fn validate_utf8(file: &mut File, len: u64, path: &Path) -> io::Result<()> {
    let mut buffer = vec![0_u8; UTF8_VALIDATION_CHUNK + 4];
    let mut pending_len = 0;
    let mut remaining = len;
    let mut offset = 0;

    while remaining > 0 {
        let read_len = remaining.min(UTF8_VALIDATION_CHUNK as u64) as usize;
        let buffered_len = pending_len + read_len;
        file.read_exact(&mut buffer[pending_len..buffered_len])?;
        remaining -= read_len as u64;

        match std::str::from_utf8(&buffer[..buffered_len]) {
            Ok(_) => pending_len = 0,
            Err(error) if error.error_len().is_none() => {
                pending_len = buffered_len - error.valid_up_to();
                buffer.copy_within(error.valid_up_to()..buffered_len, 0);
            }
            Err(error) => return Err(invalid_utf8(path, offset + error.valid_up_to() as u64)),
        }
        offset += read_len as u64;
    }

    if pending_len > 0 {
        return Err(invalid_utf8(path, len - pending_len as u64));
    }
    Ok(())
}

/// A random-access file source. The file handle is cloned only when opening.
#[derive(Debug)]
pub struct FileSource {
    file: Mutex<File>,
    len: u64,
    source_identity: FileIdentity,
    origin_id: String,
    origin_fingerprint: String,
}

impl FileSource {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let mut file = OpenOptions::new().read(true).open(path)?;
        let metadata = file.metadata()?;
        let identity = FileIdentity::from_file(&file, path)?;
        validate_utf8(&mut file, metadata.len(), path)?;
        let canonical_path = path.canonicalize()?;
        let origin_id = canonical_path
            .to_str()
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "document path is not valid UTF-8",
                )
            })?
            .to_owned();

        Ok(Self {
            file: Mutex::new(file),
            len: metadata.len(),
            source_identity: identity.clone(),
            origin_fingerprint: identity.fingerprint(),
            origin_id,
        })
    }
}

impl DocumentSource for FileSource {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_range(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("file source lock was poisoned"))?;
        let current = FileIdentity::from_file(&file, Path::new(&self.origin_id))?;
        if current != self.source_identity {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "file changed on disk since it was opened; refusing to read stale source {}",
                    self.origin_id
                ),
            ));
        }
        file.seek(io::SeekFrom::Start(offset))?;
        file.read_exact(buf)
    }

    fn refresh_origin(&mut self, origin_id: String, origin_fingerprint: String) {
        self.origin_id = origin_id;
        self.origin_fingerprint = origin_fingerprint;
    }

    fn origin_id(&self) -> Option<String> {
        Some(self.origin_id.clone())
    }

    fn origin_fingerprint(&self) -> Option<String> {
        Some(self.origin_fingerprint.clone())
    }
}

pub fn open_document(path: impl AsRef<Path>) -> Result<Document, DocumentError> {
    Ok(Document::from_source(Box::new(FileSource::open(path)?)))
}

#[derive(Debug, Clone, Copy)]
pub struct SaveOptions {
    pub preserve_permissions: bool,
}

impl Default for SaveOptions {
    fn default() -> Self {
        Self {
            preserve_permissions: true,
        }
    }
}

/// Rejects symbolic links and other non-regular replacement targets.
fn regular_target_metadata(path: &Path) -> io::Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            let file_type = metadata.file_type();
            if file_type.is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to replace symbolic link {}; save the link target explicitly instead",
                        path.display()
                    ),
                ));
            }
            if !file_type.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("refusing to replace non-regular file {}", path.display()),
                ));
            }
            Ok(Some(metadata))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn identity_changed(path: &Path) -> DocumentError {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "file changed on disk since it was opened; refusing to replace {}",
            path.display()
        ),
    )
    .into()
}

fn check_identity(path: &Path, expected: &FileIdentity) -> Result<(), DocumentError> {
    match current_identity(path) {
        Ok(actual) if actual == *expected => Ok(()),
        Ok(_) => Err(identity_changed(path)),
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!(
                "cannot verify file identity before replacing {}; refusing to replace: {error}",
                path.display()
            ),
        )
        .into()),
    }
}

/// Syncs the directory entry changed by an atomic replacement where supported.
#[cfg(unix)]
fn sync_parent_directory(parent: &Path) -> io::Result<()> {
    File::open(parent)?.sync_all()
}

#[cfg(not(unix))]
fn sync_parent_directory(_parent: &Path) -> io::Result<()> {
    // Windows does not support opening directories with the standard library.
    Ok(())
}

fn sync_parent_after_replacement(parent: &Path, path: &Path) -> Result<(), DocumentError> {
    sync_parent_directory(parent).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "replaced {} but failed to sync parent directory {}: {error}",
                path.display(),
                parent.display()
            ),
        )
        .into()
    })
}

struct SaveOutcome {
    identity: FileIdentity,
    origin_id: String,
}

fn parent_directory(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn persist_temporary(
    temporary: NamedTempFile,
    path: &Path,
    preserve_permissions: bool,
) -> io::Result<()> {
    #[cfg(windows)]
    {
        // ReplaceFileW opens the replacement without sharing, so close it first.
        let mut temporary = temporary.into_temp_path();
        match platform::windows::persist_temporary(path, &temporary, preserve_permissions) {
            Ok(()) => {
                temporary.disable_cleanup(true);
                Ok(())
            }
            Err(error) => {
                let _ = temporary.close();
                Err(error)
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = preserve_permissions;
        temporary
            .persist(path)
            .map(|_| ())
            .map_err(|error| error.error)
    }
}

fn canonical_origin_id(path: &Path) -> io::Result<String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let file_name = absolute.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "document path has no file name",
        )
    })?;
    let parent = absolute.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "document path has no parent")
    })?;
    let candidate = parent.canonicalize()?.join(file_name);
    candidate.to_str().map(str::to_owned).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "document path is not valid UTF-8",
        )
    })
}

/// Writes a sibling temporary file, syncs it, then atomically replaces the target.
/// Symbolic-link targets are rejected. Before replacement, failures leave the original
/// untouched and remove the temporary file. If syncing the parent directory fails after
/// replacement, the returned error explicitly reports that the target was already replaced.
///
/// Saving the original path verifies the document's opening fingerprint first, preventing
/// a stale snapshot from silently replacing external changes. Save As to another path is
/// allowed and becomes the document's new origin. The origin is refreshed before parent
/// directory syncing so a durability error does not make the next save conflict with our
/// own successful replacement.
pub fn save_document(
    document: &mut Document,
    path: impl AsRef<Path>,
    options: SaveOptions,
) -> Result<(), DocumentError> {
    let expected_origin_id = document.origin_id().map(str::to_owned);
    let expected_fingerprint = document.origin_fingerprint().map(str::to_owned);
    let outcome = save_with_preflight_inner(document, path.as_ref(), options, |save_path| {
        if let (Some(expected_origin_id), Some(expected_fingerprint)) =
            (&expected_origin_id, &expected_fingerprint)
        {
            let actual_origin_id = canonical_origin_id(save_path)?;
            if actual_origin_id == *expected_origin_id {
                let actual = FileIdentity::from_path(save_path)?;
                if actual.fingerprint() != *expected_fingerprint {
                    return Err(identity_changed(save_path));
                }
            }
        }
        Ok(())
    })?;

    document.set_origin(outcome.origin_id, outcome.identity.fingerprint());
    sync_parent_after_replacement(parent_directory(path.as_ref()), path.as_ref())?;
    Ok(())
}

/// Saves only if `expected_identity` still matches the file at `path`.
///
/// Passing `None` performs an unguarded save. The identity is checked before writing and
/// again immediately before replacement. As with all rename-based saves, a concurrent
/// change after the final check cannot be excluded.
pub fn save_document_if_unchanged(
    document: &Document,
    path: impl AsRef<Path>,
    options: SaveOptions,
    expected_identity: Option<&FileIdentity>,
) -> Result<(), DocumentError> {
    save_document_with_preflight(document, path, options, |path| {
        if let Some(expected) = expected_identity {
            check_identity(path, expected)?;
        }
        Ok(())
    })
}

/// Saves with a caller-supplied preflight check.
///
/// The hook runs before temporary-file creation and immediately before replacement, after
/// symlink rejection. It must be side-effect free so callers can verify document origin
/// fingerprints or enforce other conflict policies.
pub fn save_document_with_preflight<F>(
    document: &Document,
    path: impl AsRef<Path>,
    options: SaveOptions,
    preflight: F,
) -> Result<(), DocumentError>
where
    F: Fn(&Path) -> Result<(), DocumentError>,
{
    let path = path.as_ref();
    save_with_preflight_inner(document, path, options, preflight)?;
    sync_parent_after_replacement(parent_directory(path), path)
}

fn save_with_preflight_inner<F>(
    document: &Document,
    path: &Path,
    options: SaveOptions,
    preflight: F,
) -> Result<SaveOutcome, DocumentError>
where
    F: Fn(&Path) -> Result<(), DocumentError>,
{
    let parent = parent_directory(path);

    regular_target_metadata(path)?;
    let origin_id = canonical_origin_id(path)?;
    preflight(path)?;

    let mut temporary = NamedTempFile::new_in(parent)?;
    document.write_to(&mut temporary)?;
    temporary.as_file().sync_all()?;

    let metadata = regular_target_metadata(path)?;
    preflight(path)?;
    if options.preserve_permissions
        && let Some(metadata) = metadata
    {
        temporary
            .as_file()
            .set_permissions(metadata.permissions())?;
    }

    let identity = FileIdentity::from_file(temporary.as_file(), path)?;
    persist_temporary(temporary, path, options.preserve_permissions).map_err(|error| {
        DocumentError::Io(io::Error::other(format!(
            "failed to persist temporary file: {error}"
        )))
    })?;

    Ok(SaveOutcome {
        identity,
        origin_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ox_core::TextEdit;
    use tempfile::tempdir;

    #[test]
    fn opens_edits_saves_and_reopens_without_loading_whole_file() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("sample.txt");
        fs::write(&path, "hello\nworld").unwrap();
        let mut document = open_document(&path).unwrap();
        assert_eq!(document.slice(0, document.len()).unwrap(), "hello\nworld");
        document.apply_edit(TextEdit::insert(5, ", brave")).unwrap();
        save_document(&mut document, &path, SaveOptions::default()).unwrap();
        document.mark_saved();
        assert!(!document.is_dirty());
        let reopened = open_document(&path).unwrap();
        assert_eq!(
            reopened.slice(0, reopened.len()).unwrap(),
            "hello, brave\nworld"
        );
    }

    #[test]
    fn save_rejects_stale_document_after_external_change() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("stale.txt");
        fs::write(&path, "original").unwrap();
        let mut document = open_document(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "local")).unwrap();
        fs::write(&path, "external change").unwrap();

        let error = save_document(&mut document, &path, SaveOptions::default()).unwrap_err();
        assert!(error.to_string().contains("file changed on disk"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "external change");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn repeated_save_refreshes_origin_and_allows_later_edits() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("repeat.txt");
        fs::write(&path, "base").unwrap();
        let mut document = open_document(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "one")).unwrap();
        save_document(&mut document, &path, SaveOptions::default()).unwrap();
        document.apply_edit(TextEdit::insert(0, "two")).unwrap();
        save_document(&mut document, &path, SaveOptions::default()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "twoonebase");
    }

    #[cfg(windows)]
    #[test]
    fn windows_repeated_save_replaces_open_document_source() {
        for preserve_permissions in [true, false] {
            let directory = tempdir().unwrap();
            let path = directory.path().join("windows-repeat.txt");
            fs::write(&path, "base").unwrap();
            let mut document = open_document(&path).unwrap();
            let mut expected = "base".to_owned();
            let options = SaveOptions {
                preserve_permissions,
            };

            for text in ["one", "two", "three"] {
                document.apply_edit(TextEdit::insert(0, text)).unwrap();
                expected = format!("{text}{expected}");
                save_document(&mut document, &path, options).unwrap();
                assert_eq!(fs::read_to_string(&path).unwrap(), expected);
            }
        }
    }

    #[test]
    fn save_as_updates_origin_and_does_not_conflict_with_old_path() {
        let directory = tempdir().unwrap();
        let source = directory.path().join("source.txt");
        let destination = directory.path().join("destination.txt");
        fs::write(&source, "source").unwrap();
        let mut document = open_document(&source).unwrap();
        document.apply_edit(TextEdit::insert(0, "copy")).unwrap();
        save_document(&mut document, &destination, SaveOptions::default()).unwrap();
        assert_eq!(fs::read_to_string(&source).unwrap(), "source");
        assert_eq!(fs::read_to_string(&destination).unwrap(), "copysource");

        fs::write(&source, "external source change").unwrap();
        document.apply_edit(TextEdit::insert(0, "again")).unwrap();
        let error = save_document(&mut document, &destination, SaveOptions::default()).unwrap_err();
        assert!(error.to_string().contains("refusing to read stale source"));
        assert_eq!(fs::read_to_string(&destination).unwrap(), "copysource");
        assert_eq!(
            fs::read_to_string(&source).unwrap(),
            "external source change"
        );
    }

    #[test]
    fn file_source_reads_across_internal_buffer_boundaries() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("large.txt");
        let text = "0123456789汉\n".repeat(50_000);
        fs::write(&path, &text).unwrap();
        let document = open_document(&path).unwrap();
        assert_eq!(document.slice(0, document.len()).unwrap(), text);
    }

    #[test]
    fn opens_valid_utf8_split_across_validation_chunks() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("split.txt");
        let text = format!("{}汉{}", "a".repeat(UTF8_VALIDATION_CHUNK - 1), "z");
        fs::write(&path, &text).unwrap();
        let document = open_document(&path).unwrap();
        assert_eq!(document.slice(0, document.len()).unwrap(), text);
    }

    #[test]
    fn rejects_invalid_utf8_with_byte_offset() {
        let cases: &[(&[u8], u64)] = &[
            (b"ok\xff", 2),
            (&[0xf0, 0x9f, 0x92], 0),
            (&[0xe2, 0x28, 0xa1], 0),
        ];
        for (bytes, expected_offset) in cases {
            let directory = tempdir().unwrap();
            let path = directory.path().join("invalid.txt");
            fs::write(&path, bytes).unwrap();
            let error = open_document(&path).err().expect("invalid UTF-8 must fail");
            assert!(matches!(
                error,
                DocumentError::Io(ref error) if error.kind() == io::ErrorKind::InvalidData
            ));
            assert!(
                error
                    .to_string()
                    .contains(&format!("not valid UTF-8 at byte offset {expected_offset}")),
                "unexpected error: {error}"
            );
        }
    }

    #[test]
    fn rejects_truncated_utf8_across_validation_chunks() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("truncated.txt");
        let mut bytes = vec![b'a'; UTF8_VALIDATION_CHUNK - 1];
        bytes.extend_from_slice(&[0xf0, 0x9f, 0x92]);
        fs::write(&path, bytes).unwrap();
        let error = open_document(&path)
            .err()
            .expect("truncated UTF-8 must fail")
            .to_string();
        assert!(
            error.contains("not valid UTF-8 at byte offset 65535"),
            "{error}"
        );
    }

    #[test]
    fn file_source_exposes_origin_identity_and_fingerprint() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("origin.txt");
        fs::write(&path, "origin").unwrap();
        let identity = current_identity(&path).unwrap();
        assert_eq!(identity, FileIdentity::from_path(&path).unwrap());
        let source = FileSource::open(&path).unwrap();
        assert_eq!(
            source.origin_id().as_deref(),
            Some(path.canonicalize().unwrap().to_str().unwrap())
        );
        assert_eq!(source.origin_fingerprint(), Some(identity.fingerprint()));
    }

    #[test]
    fn replacement_changes_file_identity() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("identity.txt");
        fs::write(&path, "before").unwrap();
        let before = current_identity(&path).unwrap();
        let mut document = open_document(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "after")).unwrap();
        save_document(&mut document, &path, SaveOptions::default()).unwrap();
        let after = current_identity(&path).unwrap();
        assert_ne!(before, after);
        assert_ne!(before.fingerprint(), after.fingerprint());
    }

    #[test]
    fn guarded_save_rejects_external_changes_and_cleans_up() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("guarded.txt");
        fs::write(&path, "original").unwrap();
        let mut document = open_document(&path).unwrap();
        let expected = current_identity(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "local")).unwrap();
        fs::write(&path, "external change").unwrap();

        let error =
            save_document_if_unchanged(&document, &path, SaveOptions::default(), Some(&expected))
                .unwrap_err();
        assert!(matches!(
            error,
            DocumentError::Io(ref error) if error.kind() == io::ErrorKind::InvalidData
        ));
        assert!(error.to_string().contains("file changed on disk"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "external change");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn guarded_save_accepts_matching_identity() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("matching.txt");
        fs::write(&path, "original").unwrap();
        let mut document = open_document(&path).unwrap();
        let expected = current_identity(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "local")).unwrap();
        save_document_if_unchanged(&document, &path, SaveOptions::default(), Some(&expected))
            .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "localoriginal");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn preflight_failure_creates_no_temporary_file() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("preflight.txt");
        fs::write(&path, "original").unwrap();
        let document = open_document(&path).unwrap();
        let error = save_document_with_preflight(&document, &path, SaveOptions::default(), |_| {
            Err(io::Error::other("preflight rejected save").into())
        })
        .unwrap_err();
        assert!(error.to_string().contains("preflight rejected save"));
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[test]
    fn second_preflight_failure_leaves_external_contents_and_removes_temporary_file() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let directory = tempdir().unwrap();
        let path = directory.path().join("preflight.txt");
        fs::write(&path, "original").unwrap();
        let mut document = open_document(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "local")).unwrap();
        let calls = AtomicUsize::new(0);

        let error = save_document_with_preflight(&document, &path, SaveOptions::default(), |_| {
            if calls.fetch_add(1, Ordering::SeqCst) == 1 {
                fs::write(&path, "changed during save").unwrap();
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "file changed before replacement",
                )
                .into());
            }
            Ok(())
        })
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("file changed before replacement")
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(fs::read_to_string(&path).unwrap(), "changed during save");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_without_replacing_link_or_target() {
        use std::os::unix::fs::symlink;

        let directory = tempdir().unwrap();
        let target = directory.path().join("target.txt");
        let link = directory.path().join("link.txt");
        fs::write(&target, "target contents").unwrap();
        symlink(&target, &link).unwrap();
        let mut document = open_document(&target).unwrap();
        document.apply_edit(TextEdit::insert(0, "changed")).unwrap();

        let error = save_document(&mut document, &link, SaveOptions::default()).unwrap_err();
        assert!(matches!(
            error,
            DocumentError::Io(ref error) if error.kind() == io::ErrorKind::InvalidInput
        ));
        assert!(
            error
                .to_string()
                .contains("refusing to replace symbolic link")
        );
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_link(&link).unwrap(), target);
        assert_eq!(fs::read_to_string(&target).unwrap(), "target contents");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_dangling_symlink_without_creating_target() {
        use std::os::unix::fs::symlink;

        let directory = tempdir().unwrap();
        let target = directory.path().join("missing.txt");
        let link = directory.path().join("dangling.txt");
        symlink(&target, &link).unwrap();
        let mut document = Document::from_text("new contents");

        let error = save_document(&mut document, &link, SaveOptions::default()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("refusing to replace symbolic link")
        );
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(!target.exists());
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn parent_directory_can_be_synced_after_replacement() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("synced.txt");
        fs::write(&path, "original").unwrap();
        let mut document = open_document(&path).unwrap();
        document.apply_edit(TextEdit::insert(0, "saved")).unwrap();
        save_document(&mut document, &path, SaveOptions::default()).unwrap();
        sync_parent_directory(directory.path()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "savedoriginal");
    }

    #[cfg(unix)]
    #[test]
    fn parent_sync_failure_reports_that_replacement_already_happened() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("replaced.txt");
        fs::write(&path, "replacement contents").unwrap();
        let missing_parent = directory.path().join("missing-parent");
        let error = sync_parent_after_replacement(&missing_parent, &path).unwrap_err();
        assert!(matches!(
            error,
            DocumentError::Io(ref error) if error.kind() == io::ErrorKind::NotFound
        ));
        assert!(error.to_string().contains("replaced"));
        assert!(
            error
                .to_string()
                .contains("failed to sync parent directory")
        );
    }

    #[test]
    fn failed_write_leaves_original_file_unchanged() {
        struct FailingSource;
        impl DocumentSource for FailingSource {
            fn len(&self) -> u64 {
                10
            }
            fn read_range(&self, _offset: u64, _buf: &mut [u8]) -> io::Result<()> {
                Err(io::Error::other("simulated read failure"))
            }
        }

        let directory = tempdir().unwrap();
        let original_path = directory.path().join("original.txt");
        fs::write(&original_path, "original").unwrap();
        let mut document = Document::from_source(Box::new(FailingSource));
        assert!(save_document(&mut document, &original_path, SaveOptions::default()).is_err());
        assert_eq!(fs::read_to_string(&original_path).unwrap(), "original");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
