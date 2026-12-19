// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_genoffice::{DocumentFormat, GenOfficeDocument, GenOfficeSuite};
use std::path::PathBuf;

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
