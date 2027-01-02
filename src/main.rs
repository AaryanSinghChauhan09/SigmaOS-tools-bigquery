#![forbid(unsafe_code)]

//! SigmaOS-tools-bigquery — BigQuery columnar scan cost CLI.
//!
//! Commands:
//!   plan --rows N --col name:bytes [--col ...] --select a,b,c
//!        estimate scanned bytes and on-demand cost for a
//!        column-pruned SELECT
//!   cost --bytes N       cost of scanning N bytes at $6.25/TB

use std::process::ExitCode;
use SigmaOS_tools_bigquery::{BigQueryPlanner, BigQueryTable, ColumnMetadata};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: bigquery plan --rows N --col n:b ... --select a,b | cost --bytes N");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "cost" => {
            let Some(i) = args.iter().position(|a| a == "--bytes") else {
                eprintln!("usage: bigquery cost --bytes N");
                return ExitCode::from(2);
            };
            let Some(bytes) = args.get(i + 1).and_then(|s| s.parse::<u64>().ok()) else {
                eprintln!("bad --bytes value");
                return ExitCode::from(2);
            };
            let tb = bytes as f64 / 1_099_511_627_776.0;
            println!("scanned_bytes={bytes} cost_usd={:.6}", tb * 6.25);
            ExitCode::SUCCESS
        }
        "plan" => {
            let mut rows = None;
            let mut table_name = "table".to_string();
            let mut cols = Vec::new();
            let mut select: Vec<String> = Vec::new();
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--rows" => {
                        rows = args.get(i + 1).and_then(|s| s.parse::<u64>().ok());
                        i += 1;
                    }
                    "--table" => {
                        if let Some(t) = args.get(i + 1) {
                            table_name = t.clone();
                        }
                        i += 1;
                    }
                    "--col" => {
                        let Some(spec) = args.get(i + 1) else {
                            eprintln!("--col needs name:bytes");
                            return ExitCode::from(2);
                        };
                        let Some((n, b)) = spec.split_once(':') else {
                            eprintln!("bad --col spec: {spec}");
                            return ExitCode::from(2);
                        };
                        match b.parse::<usize>() {
                            Ok(bytes) => cols.push(ColumnMetadata {
                                name: n.to_string(),
                                bytes_per_row: bytes,
                            }),
                            Err(_) => {
                                eprintln!("bad bytes in --col: {spec}");
                                return ExitCode::from(2);
                            }
                        }
                        i += 1;
                    }
                    "--select" => {
                        if let Some(s) = args.get(i + 1) {
                            select = s.split(',').map(|x| x.trim().to_string()).collect();
                        }
                        i += 1;
                    }
                    other => {
                        eprintln!("unexpected arg: {other}");
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            let Some(total_rows) = rows else {
                eprintln!("plan needs --rows N");
                return ExitCode::from(2);
            };
            let table = BigQueryTable {
                name: table_name,
                total_rows,
                columns: cols,
            };
            let planner = BigQueryPlanner::new();
            let sel_refs: Vec<&str> = select.iter().map(String::as_str).collect();
            let plan = planner.plan_select(&table, &sel_refs);
            println!(
                "table={} rows={} selected={:?} scanned_bytes={} cost_usd={:.6}",
                table.name, table.total_rows, select, plan.scanned_bytes, plan.estimated_cost_usd
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
