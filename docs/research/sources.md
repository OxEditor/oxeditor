# Source register

## Baseline rules

- Retrieval/baseline date: **2026-12-15**.
- Reference-editor evidence is sanitized: vendor names, domains, and exact release identifiers are intentionally omitted.
- Findings are claims or observations to test, not OxEditor guarantees.
- Paraphrase only. Do not copy prose, screenshots, icons, binaries, plugin modules, help exports, or SDK headers.
- Record edition and verification status per compatibility row. Unresolved edition boundaries remain unresolved.

中文摘要：统一检索日期为 2026-12-15；调研结果已脱敏，只保留来源编号、结论与验收意义；资料仅作为测试线索，不复制专有内容。

## Reference product and features

| ID | Evidence summary | Used for |
| --- | --- | --- |
| SRC-REF-01 | Product positioning and audience categories | Use-case scope |
| SRC-REF-02 | Broad capability inventory and edition research | Compatibility matrix |
| SRC-REF-03 | Coding workflow guidance | Developer scenarios |
| SRC-REF-04 | Free/default-options limitations | Edition boundaries |
| SRC-REF-05 | Large-file, line-count, and progressive-editing claims | Large-file requirements |
| SRC-REF-06 | Professional range-controller behavior above 16 TB | Future controller research |
| SRC-REF-07 | Large-file sorting claims | Performance research |
| SRC-REF-08 | Scriptable macro scope | Automation requirements |

The 1 GB / 12,783,832-line search in 0.688 s example is associated with the large-file material and an older professional build on Windows 11, Ryzen 9 9950X, 64 GB RAM, SSD. Treat it as a vendor benchmark, not an independently verified result.

## Reference commands, UI, and help

| ID | Evidence summary | Used for |
| --- | --- | --- |
| SRC-REF-09 | Help root and route organization | Help information architecture |
| SRC-REF-10 | Command taxonomy | Menu and command registry |
| SRC-REF-11 | Shortcut registry | Default keymap research |
| SRC-REF-12 | Common shortcut use cases | Context-sensitive bindings |
| SRC-REF-13 | Dialog route organization | Settings/help routes |
| SRC-REF-14 | Menu customization | Custom menu requirements |
| SRC-REF-15 | Status-bar customization | Status layout requirements |
| SRC-REF-16 | Layout persistence | Window/bar layout requirements |
| SRC-REF-17 | Keyboard properties | Keymap configuration |
| SRC-REF-18 | Toolbar defaults, special bars, and customization | Toolbar baseline |
| SRC-REF-19 | New-command route metadata | Original help route alignment |

## Reference extensibility

| ID | Evidence summary | Used for |
| --- | --- | --- |
| SRC-REF-20 | Native Windows plugin scope | Plugin capability research |
| SRC-REF-21 | Native DLL/export boundary | Isolation and non-compatibility decision |

## Rust, GPUI, and platform references

| ID | Source | Used for |
| --- | --- | --- |
| SRC-TECH-01 | https://github.com/zed-industries/gpui | GPUI viability and pre-1.0 dependency pinning |
| SRC-TECH-02 | https://docs.rs/ropey/latest/ropey/ | Rope behavior; not an out-of-core M1 solution |
| SRC-TECH-03 | https://learn.microsoft.com/en-us/windows/msix/overview/ | Windows MSIX packaging |
| SRC-TECH-04 | https://snapcraft.io/docs/snap-confinement | Strict Snap filesystem/tool restrictions |
| SRC-TECH-05 | https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox | macOS scoped file access and sandboxing |
| SRC-TECH-06 | https://learn.microsoft.com/en-us/windows/apps/design/ | Windows Fluent/WinUI conventions |
| SRC-TECH-07 | https://developer.apple.com/design/human-interface-guidelines/macos | macOS Human Interface Guidelines |
| SRC-TECH-08 | https://developer.gnome.org/hig/ | GNOME Human Interface Guidelines |
| SRC-TECH-09 | https://develop.kde.org/hig/ | KDE Human Interface Guidelines |

## Repository and hosting status

Local Git supports `--object-format=sha256`, and the official GitHub REST documentation confirms `hash_algorithm=sha256` during organization repository creation. The public `OxEditor/oxeditor` repository was created through that API. An authorized push and fresh clone were verified on 2026-12-15. Hosted PR CI is separately limited to the proposed head because the default PR merge ref was unavailable; see [the SHA-256 CI limitation](../operations/github-actions-sha256.md).

The public remote is authorized and connected. Commit identity uses the verified GitHub noreply address. Signing, store credentials, approvals, and release publication remain separate human-authorized gates.

## Research workflow

For each new finding, record:

1. Sanitized source ID and retrieval date.
2. Edition/version or explicit uncertainty.
3. Claimed behavior and any platform qualification.
4. Verification status: `documented`, `observed`, or `unverified`.
5. Stable OxEditor capability ID.
6. Acceptance test, milestone, and deliberate deviation.

Keep the [compatibility matrix](../compatibility/matrix.csv) machine-readable and link detailed notes back here.
