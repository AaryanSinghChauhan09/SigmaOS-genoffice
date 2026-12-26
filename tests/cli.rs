// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_genoffice::{DocumentFormat, GenOfficeDocument, GenOfficeSuite};
use std::path::PathBuf;
use std::process::Command;

#[test]
fn genoffice_document_and_suite_register() {
    // Arrange
    let doc = GenOfficeDocument::new(
        PathBuf::from("notes.pdf"),
        DocumentFormat::Pdf,
        "SigmaOS Notes",
    );
    let mut suite = GenOfficeSuite::new();

    // Act
    suite.register_app("docs");

    // Assert
    assert_eq!(doc.mime_type(), "application/pdf");
    assert!(suite.has_app("docs"));
    assert!(!suite.has_app("missing"));
}

#[test]
fn cli_inspect_and_export_pwa_work_aaa() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos_genoffice");
    let out_dir =
        std::env::temp_dir().join(format!("sigmaos-genoffice-pwa-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);

    // Act
    let inspect = Command::new(bin)
        .args(["inspect", "report.md", "--json"])
        .output()
        .unwrap();
    let export = Command::new(bin)
        .args(["export-pwa", "--out", out_dir.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    let html = std::fs::read_to_string(out_dir.join("index.html")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&out_dir);

    // Assert
    assert!(inspect.status.success());
    assert!(String::from_utf8_lossy(&inspect.stdout).contains("text/markdown"));
    assert!(export.status.success());
    assert!(html.contains("SigmaOS GenOffice"));
    assert!(!html.contains("https://"));
}
