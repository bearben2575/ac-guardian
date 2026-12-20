# Security Policy

## Safety Model
- AC Guardian runs as a **standard user** by default and elevates via Windows UAC (`runas`) only when performing service control or MSI installation.
- MSI installation is restricted to files strictly inside `RLSDownload` (canonicalized path check) **and** verified with a valid `ASUSTeK` Authenticode signature.
- Service control is restricted to an explicit allowlist of Armoury Crate Windows services.
- Diagnostic exports automatically redact `USERNAME`, `COMPUTERNAME`, Windows SIDs, and `PPID` fields.

## Reporting a Vulnerability
Please open a GitHub Security Advisory (private vulnerability reporting) instead of filing a public issue with sensitive details.
