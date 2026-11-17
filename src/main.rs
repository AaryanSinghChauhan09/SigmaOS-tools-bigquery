//! SigmaOS-tools-bigquery — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_tools_bigquery_lib::Component;

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-tools-bigquery: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-tools-bigquery: ok");
}
