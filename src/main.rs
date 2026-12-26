// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! CLI entrypoint for `sigmaos-genoffice`.

use sigmaos_genoffice::{export_pwa, serve_pwa, DocumentFormat, GenOfficeDocument};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-genoffice <command> [args]\n\
commands:\n\
  inspect <FILE> [--json]         detect format and MIME type\n\
  export-pwa --out DIR [--json]   write zero-CDN offline GenOffice PWA bundle\n\
  serve [--port N]                serve GenOffice PWA on 127.0.0.1 (default: 8422)\n\
  --version, -V | --help, -h";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("sigmaos-genoffice {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let json = args.iter().any(|a| a == "--json");

    match args[0].as_str() {
        "inspect" => {
            let Some(file) = args.get(1) else {
                eprintln!("sigmaos-genoffice: inspect requires <FILE>");
                return ExitCode::from(2);
            };
            let path = PathBuf::from(file);
            let Some(fmt) = DocumentFormat::from_path(&path) else {
                eprintln!(
                    "sigmaos-genoffice: unsupported extension: {}",
                    path.display()
                );
                return ExitCode::FAILURE;
            };
            let doc = GenOfficeDocument::new(path, fmt, file.clone()).mark_offline_ready();
            if json {
                println!(
                    "{{\"path\":\"{}\",\"mime\":\"{}\",\"offline_ready\":{}}}",
                    doc.path.display(),
                    doc.mime_type(),
                    doc.offline_ready
                );
            } else {
                println!("{} ({})", doc.path.display(), doc.mime_type());
            }
            ExitCode::SUCCESS
        }
        "export-pwa" => {
            let out = args
                .iter()
                .position(|a| a == "--out")
                .and_then(|i| args.get(i + 1))
                .map(PathBuf::from);
            let Some(out_dir) = out else {
                eprintln!("sigmaos-genoffice: export-pwa requires --out DIR");
                return ExitCode::from(2);
            };
            match export_pwa(&out_dir) {
                Ok(files) => {
                    if json {
                        println!(
                            "{{\"exported\":{},\"out\":\"{}\"}}",
                            files.len(),
                            out_dir.display()
                        );
                    } else {
                        for f in files {
                            println!("exported: {}", f.display());
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-genoffice: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let port = args
                .iter()
                .position(|a| a == "--port")
                .and_then(|i| args.get(i + 1))
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(8422);
            if let Err(e) = serve_pwa(port) {
                eprintln!("sigmaos-genoffice: {e}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-genoffice: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
