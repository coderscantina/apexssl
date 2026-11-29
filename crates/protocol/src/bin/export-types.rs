//! Writes the generated TypeScript types and OpenAPI document, or checks them for drift.
//!
//! `cargo run -p apexssl-protocol --bin export-types` regenerates.
//! `cargo run -p apexssl-protocol --bin export-types -- --check` exits 1 on any difference.

use std::io;
use std::process::ExitCode;

use apexssl_protocol::export;

fn main() -> io::Result<ExitCode> {
    let check = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => {
            eprintln!("usage: export-types [--check]");
            return Ok(ExitCode::from(2));
        }
    };
    let output = export::generate()?;
    let web_dir = export::web_dir();
    let openapi_path = export::openapi_path();

    if !check {
        export::write(&output, &web_dir, &openapi_path)?;
        println!("wrote {} files to {}", output.web.len(), web_dir.display());
        println!("wrote {}", openapi_path.display());
        return Ok(ExitCode::SUCCESS);
    }

    let problems = export::drift(&output, &web_dir, &openapi_path)?;
    if problems.is_empty() {
        println!(
            "generated contract is up to date ({} files)",
            output.web.len() + 1
        );
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("generated contract drifted; run export-types and commit the result:");
    for problem in problems {
        eprintln!("  {problem}");
    }
    Ok(ExitCode::FAILURE)
}
