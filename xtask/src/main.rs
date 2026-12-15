#![forbid(unsafe_code)]

use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use ox_core::LineIndex;
use sha2::{Digest, Sha256};

const PATTERN: &str = "OxEditor deterministic large-file fixture — 0123456789 — 汉😀\n";
const FIXTURE_CHUNK_BYTES: usize = 1024 * 1024;
const FIRST_WINDOW_BYTES: u64 = 64 * 1024;
const FIRST_WINDOW_READ_BUDGET: Duration = Duration::from_secs(3);
const RSS_GROWTH_BUDGET_BYTES: u64 = 256 * 1024 * 1024;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("fixture") => {
            let path = args
                .next()
                .map(PathBuf::from)
                .ok_or("usage: xtask fixture <path> --bytes <n>")?;
            let bytes = parse_bytes(args)?;
            generate_fixture(&path, bytes)?;
            Ok(())
        }
        Some("benchmark") => {
            let path = args
                .next()
                .map(PathBuf::from)
                .ok_or("usage: xtask benchmark <path> [--expected-sha256 <sha256>]")?;
            let expected_sha256 = parse_expected_sha256(args)?;
            benchmark(&path, expected_sha256.as_deref())
        }
        Some("validate") if args.next().as_deref() == Some("docs") => {
            validate_docs(parse_validation_args(args)?)
        }
        _ => Err(
            "usage: xtask fixture <path> --bytes <n> | xtask benchmark <path> [--expected-sha256 <sha256>] | xtask validate docs [--root <path>]"
                .into(),
        ),
    }
}

fn parse_expected_sha256(mut args: impl Iterator<Item = String>) -> Result<Option<String>, String> {
    let mut expected = None;
    while let Some(argument) = args.next() {
        if argument == "--expected-sha256" {
            let value = args.next().ok_or("--expected-sha256 requires a value")?;
            expected = Some(normalize_expected_sha256(&value)?);
        } else {
            return Err(format!("unknown argument: {argument}"));
        }
    }
    Ok(expected)
}

fn normalize_expected_sha256(expected: &str) -> Result<String, String> {
    if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("--expected-sha256 must be exactly 64 hexadecimal characters".into());
    }
    Ok(expected.to_ascii_lowercase())
}

fn verify_expected_sha256(actual: &str, expected: Option<&str>) -> Result<(), String> {
    let Some(expected) = expected else {
        return Ok(());
    };
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(format!(
            "fixture SHA-256 mismatch: expected {expected}, got {actual}"
        ))
    }
}

fn parse_bytes(args: impl Iterator<Item = String>) -> Result<u64, String> {
    let mut bytes = None;
    let mut iterator = args;
    while let Some(argument) = iterator.next() {
        if argument == "--bytes" {
            bytes = Some(
                iterator
                    .next()
                    .ok_or("--bytes requires a value")?
                    .parse::<u64>()
                    .map_err(|_| "byte count must be an integer")?,
            );
        } else {
            return Err(format!("unknown argument: {argument}"));
        }
    }
    bytes.ok_or_else(|| "--bytes is required".to_string())
}

fn generate_fixture(path: &Path, target_bytes: u64) -> Result<(), String> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let started = Instant::now();
    let file = File::create(path).map_err(|error| error.to_string())?;
    let mut writer = BufWriter::with_capacity(FIXTURE_CHUNK_BYTES, file);
    let mut hasher = Sha256::new();
    let written = write_fixture(
        &mut HashingWriter {
            inner: &mut writer,
            hasher: &mut hasher,
        },
        PATTERN,
        target_bytes,
        FIXTURE_CHUNK_BYTES,
    )?;
    writer.flush().map_err(|error| error.to_string())?;
    writer
        .get_ref()
        .sync_all()
        .map_err(|error| error.to_string())?;
    let hash = hasher.finalize();
    println!(
        "path={}\nbytes={written}\nsha256={hash:x}\nelapsed_ms={}",
        path.display(),
        started.elapsed().as_millis()
    );
    Ok(())
}

fn write_fixture(
    writer: &mut impl Write,
    pattern: &str,
    target_bytes: u64,
    chunk_capacity: usize,
) -> Result<u64, String> {
    if pattern.is_empty() {
        return Err("fixture pattern must not be empty".into());
    }
    let chunk_capacity = u64::try_from(chunk_capacity)
        .map_err(|_| "fixture chunk capacity is too large".to_string())?;
    if chunk_capacity == 0 {
        return Err("fixture chunk capacity must be greater than zero".into());
    }
    if target_bytes == 0 {
        return Ok(0);
    }

    let pattern = pattern.as_bytes();
    let mut chunk = Vec::with_capacity(chunk_capacity as usize);
    let mut written = 0u64;
    while written < target_bytes {
        let remaining = target_bytes - written;
        let chunk_len = remaining.min(chunk_capacity) as usize;
        chunk.resize(chunk_len, 0);
        let pattern_offset = (written % pattern.len() as u64) as usize;
        for (index, byte) in chunk.iter_mut().enumerate() {
            *byte = pattern[(pattern_offset + index) % pattern.len()];
        }

        // Chunks begin at a code-point boundary. A chunk may end in a partial
        // code point, so retain only the prefix accepted by the UTF-8 validator.
        let valid_len = match std::str::from_utf8(&chunk) {
            Ok(_) => chunk.len(),
            Err(error) => error.valid_up_to(),
        };
        let final_chunk = remaining <= chunk_capacity;
        if final_chunk {
            // Preserve the requested byte count without splitting a code point.
            chunk[valid_len..].fill(b'x');
            writer
                .write_all(&chunk)
                .map_err(|error| error.to_string())?;
            written += chunk_len as u64;
        } else {
            if valid_len == 0 {
                return Err("fixture chunk capacity is smaller than a code point".into());
            }
            writer
                .write_all(&chunk[..valid_len])
                .map_err(|error| error.to_string())?;
            written += valid_len as u64;
        }
    }
    Ok(written)
}

struct HashingWriter<'a, W> {
    inner: &'a mut W,
    hasher: &'a mut Sha256,
}

impl<W: Write> Write for HashingWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let written = self.inner.write(bytes)?;
        self.hasher.update(&bytes[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

fn benchmark(path: &Path, expected_sha256: Option<&str>) -> Result<(), String> {
    let rss_before = resident_bytes();
    let started = Instant::now();
    let mut document = ox_fs::open_document(path).map_err(|error| error.to_string())?;
    let open_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let first_window = document
        .read_range(0, document.len().min(FIRST_WINDOW_BYTES))
        .map_err(|error| error.to_string())?;
    let first_window_read = started.elapsed();

    let started = Instant::now();
    let line_index = LineIndex::build(&document).map_err(|error| error.to_string())?;
    let index_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let end_position = line_index
        .line_col(&document, document.len())
        .map_err(|error| error.to_string())?;
    let position_ms = started.elapsed().as_millis();

    let started = Instant::now();
    let mut hasher = Sha256::new();
    let mut hash_writer = HashWriter {
        hasher: &mut hasher,
    };
    document
        .write_to(&mut hash_writer)
        .map_err(|error| error.to_string())?;
    let stream_ms = started.elapsed().as_millis();
    let hash = hasher.finalize();
    let actual_sha256 = format!("{hash:x}");
    verify_expected_sha256(&actual_sha256, expected_sha256)?;
    let rss_after = resident_bytes();

    let roundtrip_directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let roundtrip_path = roundtrip_directory.path().join("roundtrip.txt");
    let started = Instant::now();
    ox_fs::save_document(&mut document, &roundtrip_path, Default::default())
        .map_err(|error| error.to_string())?;
    let save_ms = started.elapsed().as_millis();
    let reopened = ox_fs::open_document(&roundtrip_path).map_err(|error| error.to_string())?;
    let mut reopened_hasher = Sha256::new();
    reopened
        .write_to(&mut HashWriter {
            hasher: &mut reopened_hasher,
        })
        .map_err(|error| error.to_string())?;
    let reopened_hash = reopened_hasher.finalize();
    let reopened_sha256 = format!("{reopened_hash:x}");
    if actual_sha256 != reopened_sha256 {
        return Err(format!(
            "save/reopen SHA-256 mismatch: source {actual_sha256}, reopened {reopened_sha256}"
        ));
    }

    let rss_growth = match (rss_before, rss_after) {
        (Some(before), Some(after)) => Some(after.saturating_sub(before)),
        _ => None,
    };
    let measurements = BudgetMeasurements {
        rss_growth,
        first_window_read,
    };
    let mut budget_failures = measurements.failures();
    if cfg!(target_os = "linux") && rss_growth.is_none() {
        budget_failures.push("Linux RSS measurement unavailable; cannot enforce RSS budget".into());
    }
    let budget_status = if budget_failures.is_empty() {
        "passed"
    } else {
        "failed"
    };
    let first_window_read_budget_status = if first_window_read > FIRST_WINDOW_READ_BUDGET {
        "failed"
    } else {
        "passed"
    };
    let rss_budget_status = match rss_growth {
        Some(growth) if growth > RSS_GROWTH_BUDGET_BYTES => "failed",
        Some(_) => "passed",
        None if cfg!(target_os = "linux") => "failed_measurement_unavailable",
        None => "skipped_unsupported_platform",
    };

    println!(
        "measurement_scope=headless_core_only\n\
         rendered_gui_viewport_measured=false\n\
         warm_viewport_scrolling_measured=false\n\
         search_measured=false\n\
         editing_measured=false\n\
         document_owned_heap_measured=false\n\
         rss_excludes_os_page_cache_and_gpu=true\n\
         path={}\n\
         bytes={}\n\
         open_ms={open_ms}\n\
         first_window_read_bytes={}\n\
         first_window_read_ms={}\n\
         first_window_read_budget_ms={}\n\
         first_window_read_budget_status={first_window_read_budget_status}\n\
         first_window_read_scope=read_range_only_not_rendered_gui\n\
         line_index_ms={index_ms}\n\
         end_position_ms={position_ms}\n\
         end_line={}\n\
         end_column={}\n\
         stream_sha256={actual_sha256}\n\
         expected_sha256={}\n\
         expected_sha256_status={}\n\
         stream_ms={stream_ms}\n\
         save_roundtrip_ms={save_ms}\n\
         roundtrip_sha256={reopened_sha256}\n\
         roundtrip_sha256_verified=true\n\
         rss_measurement_scope=before_open_through_index_and_stream\n\
         rss_before_bytes={}\n\
         rss_after_bytes={}\n\
         rss_growth_bytes={}\n\
         rss_growth_budget_bytes={RSS_GROWTH_BUDGET_BYTES}\n\
         rss_budget_status={rss_budget_status}\n\
         budget_status={budget_status}",
        path.display(),
        document.len(),
        first_window.len(),
        first_window_read.as_millis(),
        FIRST_WINDOW_READ_BUDGET.as_millis(),
        end_position.line,
        end_position.column,
        expected_sha256.unwrap_or("not_provided"),
        if expected_sha256.is_some() {
            "verified"
        } else {
            "not_checked"
        },
        rss_before
            .map(|bytes| bytes.to_string())
            .unwrap_or_else(|| "unavailable".into()),
        rss_after
            .map(|bytes| bytes.to_string())
            .unwrap_or_else(|| "unavailable".into()),
        rss_growth
            .map(|bytes| bytes.to_string())
            .unwrap_or_else(|| "unavailable".into()),
    );

    if budget_failures.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "benchmark budgets exceeded: {}",
            budget_failures.join("; ")
        ))
    }
}

struct BudgetMeasurements {
    rss_growth: Option<u64>,
    first_window_read: Duration,
}

impl BudgetMeasurements {
    fn failures(&self) -> Vec<String> {
        let mut failures = Vec::new();
        if self.first_window_read > FIRST_WINDOW_READ_BUDGET {
            failures.push(format!(
                "bounded first-window read took {:?}, budget is {:?} (core read only, not a rendered GUI viewport)",
                self.first_window_read, FIRST_WINDOW_READ_BUDGET
            ));
        }
        if let Some(growth) = self.rss_growth
            && growth > RSS_GROWTH_BUDGET_BYTES
        {
            failures.push(format!(
                "Linux RSS growth is {growth} bytes, budget is {RSS_GROWTH_BUDGET_BYTES} bytes"
            ));
        }
        failures
    }
}

fn parse_validation_args(mut args: impl Iterator<Item = String>) -> Result<PathBuf, String> {
    let mut root = None;
    while let Some(argument) = args.next() {
        if argument != "--root" {
            return Err(format!("unknown validation argument: {argument}"));
        }
        if root.is_some() {
            return Err("--root may only be specified once".into());
        }
        root = Some(
            args.next()
                .map(PathBuf::from)
                .ok_or("--root requires a path")?,
        );
    }
    Ok(root.unwrap_or_else(|| PathBuf::from(".")))
}

fn validate_docs(root: PathBuf) -> Result<(), String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("cannot open {}: {error}", root.display()))?;
    let matrix_path = root.join("docs/compatibility/matrix.csv");
    let matrix = std::fs::read_to_string(&matrix_path)
        .map_err(|error| format!("cannot read {}: {error}", matrix_path.display()))?;
    let row_count = validate_matrix(&matrix)?;
    let (markdown_count, link_count) = validate_markdown_links(&root)?;
    println!(
        "validation=passed\nmatrix_rows={row_count}\nmarkdown_files={markdown_count}\nlocal_links={link_count}\nexternal_links=not_fetched"
    );
    Ok(())
}

const MATRIX_HEADER: &[&str] = &[
    "capability_id",
    "source_ref",
    "edition",
    "status",
    "acceptance_test",
    "milestone",
    "claimed_behavior",
    "verification",
    "platform_deviation",
    "retrieved_on",
];

fn parse_csv(input: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut characters = input.chars().peekable();
    while let Some(character) = characters.next() {
        if quoted {
            if character == '"' {
                if characters.peek() == Some(&'"') {
                    characters.next();
                    field.push('"');
                } else {
                    quoted = false;
                    if matches!(characters.peek(), Some(',' | '\n' | '\r') | None) {
                        // A closed quote must be followed by a delimiter or end of input.
                    } else {
                        return Err("unexpected character after closing CSV quote".into());
                    }
                }
            } else {
                field.push(character);
            }
        } else {
            match character {
                '"' if field.is_empty() => quoted = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' if characters.peek() == Some(&'\n') => {}
                character => field.push(character),
            }
        }
    }
    if quoted {
        return Err("unterminated quoted CSV field".into());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn validate_matrix(input: &str) -> Result<usize, String> {
    let rows = parse_csv(input)?;
    let header = rows.first().ok_or("compatibility matrix is empty")?;
    if header.len() != MATRIX_HEADER.len()
        || header
            .iter()
            .zip(MATRIX_HEADER)
            .any(|(actual, expected)| actual != expected)
    {
        return Err(format!(
            "compatibility matrix header must be: {}",
            MATRIX_HEADER.join(",")
        ));
    }
    let mut identifiers = std::collections::BTreeSet::new();
    for (index, row) in rows.iter().enumerate().skip(1) {
        let line = index + 1;
        if row.len() != MATRIX_HEADER.len() {
            return Err(format!(
                "matrix line {line}: expected 10 columns, got {}",
                row.len()
            ));
        }
        for (column, value) in row.iter().zip(MATRIX_HEADER) {
            if *value != "platform_deviation" && *value != "verification" && value.trim().is_empty()
            {
                return Err(format!("matrix line {line}: empty {column}"));
            }
        }
        let id = &row[0];
        let (prefix, suffix) = id
            .rsplit_once('-')
            .ok_or_else(|| format!("matrix line {line}: invalid capability ID {id}"))?;
        if prefix.is_empty()
            || !prefix
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte == b'-')
            || suffix.is_empty()
            || !suffix.bytes().all(|byte| byte.is_ascii_digit())
            || suffix.starts_with('0')
        {
            return Err(format!("matrix line {line}: invalid capability ID {id}"));
        }
        if !identifiers.insert(id) {
            return Err(format!("matrix line {line}: duplicate capability ID {id}"));
        }
        let source_ref = &row[1];
        let valid_source = source_ref
            .strip_prefix("SRC-REF-")
            .or_else(|| source_ref.strip_prefix("SRC-TECH-"))
            .is_some_and(|suffix| {
                !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
            });
        if !valid_source {
            return Err(format!(
                "matrix line {line}: source_ref must be a sanitized SRC-REF-* or SRC-TECH-* identifier"
            ));
        }
        if !matches!(
            row[3].as_str(),
            "planned" | "in-progress" | "verified" | "deviation"
        ) {
            return Err(format!("matrix line {line}: unsupported status {}", row[3]));
        }
        if !(row[5] == "M0"
            || row[5] == "M1"
            || row[5] == "M2"
            || row[5] == "M3"
            || row[5] == "M4"
            || row[5] == "M5")
        {
            return Err(format!("matrix line {line}: invalid milestone {}", row[5]));
        }
        validate_iso_date(&row[9])
            .map_err(|error| format!("matrix line {line}: invalid retrieved_on: {error}"))?;
    }
    Ok(rows.len() - 1)
}

fn validate_iso_date(value: &str) -> Result<(), String> {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return Err("expected YYYY-MM-DD".into());
    }
    let year = value[0..4].parse::<u32>().map_err(|_| "invalid year")?;
    let month = value[5..7].parse::<u32>().map_err(|_| "invalid month")?;
    let day = value[8..10].parse::<u32>().map_err(|_| "invalid day")?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err("month out of range".into()),
    };
    if day == 0 || day > days {
        return Err("day out of range".into());
    }
    Ok(())
}

fn validate_markdown_links(root: &Path) -> Result<(usize, usize), String> {
    let mut pending = vec![root.to_path_buf()];
    let mut markdown_files = Vec::new();
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(&directory)
            .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| error.to_string())?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == ".git" || name == "target" || name == "node_modules" {
                continue;
            }
            let file_type = entry.file_type().map_err(|error| error.to_string())?;
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "md") {
                markdown_files.push(path);
            }
        }
    }
    markdown_files.sort();
    let mut link_count = 0;
    let mut failures = Vec::new();
    for path in &markdown_files {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        for (line_number, line) in text.lines().enumerate() {
            for destination in markdown_link_destinations(line) {
                if destination.starts_with('#')
                    || destination.contains("://")
                    || destination.starts_with("mailto:")
                    || destination.starts_with("tel:")
                {
                    continue;
                }
                link_count += 1;
                let destination = destination.split(['#', '?']).next().unwrap_or("");
                if destination.is_empty() {
                    continue;
                }
                let relative = destination.strip_prefix('/').unwrap_or(destination);
                let mut target = path.parent().unwrap_or(root).to_path_buf();
                let mut escaped = false;
                let mut depth = target.components().count();
                for component in Path::new(relative).components() {
                    match component {
                        std::path::Component::Normal(component) => {
                            target.push(component);
                            depth += 1;
                        }
                        std::path::Component::ParentDir => {
                            if depth <= root.components().count() {
                                escaped = true;
                                break;
                            }
                            target.pop();
                            depth -= 1;
                        }
                        std::path::Component::CurDir => {}
                        _ => {}
                    }
                }
                if escaped {
                    failures.push(format!(
                        "{}:{line_number}: link escapes repository: {destination}",
                        path.display()
                    ));
                    continue;
                }
                if target.is_dir() {
                    target.push("index.md");
                }
                if !failures.last().is_some_and(|failure| {
                    failure.starts_with(&format!("{}:{line_number}:", path.display()))
                }) && !target.is_file()
                {
                    failures.push(format!(
                        "{}:{line_number}: broken local link: {destination}",
                        path.display()
                    ));
                }
            }
        }
    }
    if failures.is_empty() {
        Ok((markdown_files.len(), link_count))
    } else {
        Err(format!(
            "local link validation failed:\n{}",
            failures.join("\n")
        ))
    }
}

fn markdown_link_destinations(line: &str) -> Vec<String> {
    let mut destinations = Vec::new();
    let mut remaining = line;
    while let Some(start) = remaining.find("](") {
        remaining = &remaining[start + 2..];
        let Some(end) = remaining.find(')') else {
            break;
        };
        let destination = remaining[..end].trim();
        let destination = destination
            .strip_prefix('<')
            .and_then(|value| value.split_once('>').map(|(value, _)| value))
            .unwrap_or(destination)
            .split_whitespace()
            .next()
            .unwrap_or("");
        if !destination.is_empty() {
            destinations.push(destination.to_string());
        }
        remaining = &remaining[end + 1..];
    }
    destinations
}

struct HashWriter<'a> {
    hasher: &'a mut Sha256,
}

impl Write for HashWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.hasher.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn resident_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let value = line.strip_prefix("VmRSS:")?.trim().strip_suffix(" kB")?;
        value.parse::<u64>().ok().map(|kb| kb * 1024)
    })
}

#[cfg(not(target_os = "linux"))]
fn resident_bytes() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_bytes(target_bytes: u64, chunk_capacity: usize) -> Vec<u8> {
        let mut output = Vec::new();
        let written = write_fixture(&mut output, PATTERN, target_bytes, chunk_capacity).unwrap();
        assert_eq!(written, target_bytes);
        output
    }

    fn reference_fixture_bytes(target_bytes: usize) -> Vec<u8> {
        let mut output = Vec::with_capacity(target_bytes);
        let mut pattern = PATTERN.chars().cycle();
        while output.len() < target_bytes {
            let character = pattern.next().unwrap();
            let mut encoded = [0u8; 4];
            let encoded = character.encode_utf8(&mut encoded).as_bytes();
            let remaining = target_bytes - output.len();
            if encoded.len() <= remaining {
                output.extend_from_slice(encoded);
            } else {
                output.resize(target_bytes, b'x');
            }
        }
        output
    }

    #[test]
    fn fixture_writer_is_exact_and_valid_across_chunk_and_code_point_boundaries() {
        for chunk_capacity in [4, 7, 16, 31, 64, PATTERN.len(), PATTERN.len() + 1] {
            for target_bytes in 0..=512u64 {
                let actual = fixture_bytes(target_bytes, chunk_capacity);
                assert_eq!(actual.len() as u64, target_bytes);
                assert!(std::str::from_utf8(&actual).is_ok());
                assert_eq!(actual, reference_fixture_bytes(target_bytes as usize));
            }
        }
    }

    #[test]
    fn generated_fixture_regression_is_exact_and_valid_utf8() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.txt");
        for target_bytes in [0, 1, 2, 3, 1_000_003, 26_214_401] {
            generate_fixture(&path, target_bytes).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            assert_eq!(bytes.len() as u64, target_bytes);
            assert!(std::str::from_utf8(&bytes).is_ok());
        }
    }

    #[test]
    fn expected_sha256_is_verified_independently() {
        let actual = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify_expected_sha256(actual, Some(actual)).is_ok());
        assert!(verify_expected_sha256(actual, Some(&actual.to_uppercase())).is_ok());
        let error = verify_expected_sha256(actual, Some(&"0".repeat(64))).unwrap_err();
        assert!(error.contains("fixture SHA-256 mismatch"));
        assert!(verify_expected_sha256(actual, None).is_ok());
    }

    #[test]
    fn expected_sha256_argument_requires_a_complete_digest() {
        assert_eq!(
            parse_expected_sha256(["--expected-sha256".into(), "AB".repeat(32)].into_iter())
                .unwrap(),
            Some("ab".repeat(32))
        );
        for invalid in ["", "abc", &"g".repeat(64), &"a".repeat(63), &"a".repeat(65)] {
            assert!(normalize_expected_sha256(invalid).is_err());
        }
        assert!(parse_expected_sha256(["--expected-sha256".into()].into_iter()).is_err());
        assert!(parse_expected_sha256(["--unknown".into()].into_iter()).is_err());
    }

    #[test]
    fn budgets_allow_exact_limits_and_reject_excess() {
        let at_limits = BudgetMeasurements {
            rss_growth: Some(RSS_GROWTH_BUDGET_BYTES),
            first_window_read: FIRST_WINDOW_READ_BUDGET,
        };
        assert!(at_limits.failures().is_empty());

        let over_limits = BudgetMeasurements {
            rss_growth: Some(RSS_GROWTH_BUDGET_BYTES + 1),
            first_window_read: FIRST_WINDOW_READ_BUDGET + Duration::from_nanos(1),
        };
        let failures = over_limits.failures();
        assert_eq!(failures.len(), 2);
        assert!(failures[0].contains("bounded first-window read"));
        assert!(failures[0].contains("not a rendered GUI viewport"));
        assert!(failures[1].contains("Linux RSS growth"));
    }

    #[test]
    fn csv_parser_handles_quotes_commas_newlines_and_crlf() {
        let rows = parse_csv(
            "a,b\r\n\"quoted, value\",\"line one\nline two\"\r\n\"say \"\"hi\"\"\",last\r\n",
        )
        .unwrap();
        assert_eq!(
            rows,
            vec![
                vec!["a".to_string(), "b".to_string()],
                vec![
                    "quoted, value".to_string(),
                    "line one\nline two".to_string()
                ],
                vec!["say \"hi\"".to_string(), "last".to_string()],
            ]
        );
        assert!(parse_csv("a,\"unterminated").is_err());
        assert!(parse_csv("a,\"closed\"junk").is_err());
    }

    #[test]
    fn matrix_validation_checks_schema_ids_status_and_dates() {
        let mut row: Vec<String> = vec![
            "CORE-1",
            "SRC-REF-1",
            "Unspecified",
            "planned",
            "CORE-1-test",
            "M1",
            "Behavior",
            "pending",
            "None",
            "2026-12-15",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        let csv = |row: &[String]| {
            format!(
                "{}\n{}\n",
                MATRIX_HEADER.join(","),
                row.iter()
                    .map(|value| format!("\"{value}\""))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        assert_eq!(validate_matrix(&csv(&row)).unwrap(), 1);
        row[0] = "core-1".into();
        assert!(
            validate_matrix(&csv(&row))
                .unwrap_err()
                .contains("invalid capability")
        );
        row[0] = "CORE-01".into();
        assert!(validate_matrix(&csv(&row)).is_err());
        row[0] = "CORE-1".into();
        row[3] = "complete".into();
        assert!(
            validate_matrix(&csv(&row))
                .unwrap_err()
                .contains("unsupported status")
        );
        row[3] = "planned".into();
        row[9] = "2026-02-29".into();
        assert!(validate_matrix(&csv(&row)).is_err());
        row[9] = "2024-02-29".into();
        assert!(validate_matrix(&csv(&row)).is_ok());
        let row_text = row
            .iter()
            .map(|value| format!("\"{value}\""))
            .collect::<Vec<_>>()
            .join(",");
        assert!(
            validate_matrix(&format!(
                "{}\n{row_text}\n{row_text}\n",
                MATRIX_HEADER.join(",")
            ))
            .is_err()
        );
        assert!(validate_matrix("wrong,header\n").is_err());
    }

    #[test]
    fn local_links_resolve_directories_and_reject_broken_or_escaping_paths() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("docs/guide")).unwrap();
        std::fs::write(root.path().join("docs/guide/index.md"), "# Guide\n").unwrap();
        std::fs::write(
            root.path().join("docs/index.md"),
            "[guide](guide/)\n[external](https://example.com)\n[anchor](#heading)\n[image](image.png \"title\")\n",
        )
        .unwrap();
        std::fs::write(root.path().join("docs/image.png"), []).unwrap();
        assert_eq!(validate_markdown_links(root.path()).unwrap(), (2, 2));
        std::fs::write(root.path().join("docs/index.md"), "[missing](missing.md)\n").unwrap();
        assert!(
            validate_markdown_links(root.path())
                .unwrap_err()
                .contains("broken local link")
        );
        std::fs::write(
            root.path().join("docs/index.md"),
            "[escape](../../outside.md)\n",
        )
        .unwrap();
        assert!(
            validate_markdown_links(root.path())
                .unwrap_err()
                .contains("escapes repository")
        );
        std::fs::write(
            root.path().join("docs/index.md"),
            "[code](<guide/index.md>)\n",
        )
        .unwrap();
        assert!(validate_markdown_links(root.path()).is_ok());
    }

    #[test]
    fn unavailable_rss_does_not_fabricate_a_measurement() {
        let measurements = BudgetMeasurements {
            rss_growth: None,
            first_window_read: Duration::ZERO,
        };
        assert!(measurements.failures().is_empty());
    }
}
