//! Reads transactions from a CSV file, such as a Dune export.

use crate::models::Transaction;
use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Deserialize;
use std::io::Read;

#[derive(Deserialize)]
struct Line {
    tx_hash: String,
    block_time: String,
    from_address: String,
    to_address: Option<String>,
    value_eth: f64,
    is_contract_call: String,
}

/// Accepts 2026-01-17T10:00:00Z and Dune's 2026-01-17 10:00:00.000 UTC.
fn parse_time(text: &str) -> Result<DateTime<Utc>> {
    if let Ok(t) = DateTime::parse_from_rfc3339(text) {
        return Ok(t.with_timezone(&Utc));
    }
    let plain = text.trim_end_matches(" UTC");
    NaiveDateTime::parse_from_str(plain, "%Y-%m-%d %H:%M:%S%.f")
        .map(|t| t.and_utc())
        .with_context(|| format!("cannot read the time {text}"))
}

pub fn read_csv(source: impl Read) -> Result<Vec<Transaction>> {
    csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(source)
        .deserialize()
        .enumerate()
        .map(|(i, line)| {
            let row = i + 2; // Row 1 is the header.
            let line: Line = line.with_context(|| format!("row {row}"))?;
            Ok(Transaction {
                tx_hash: line.tx_hash.to_lowercase(),
                block_time: parse_time(&line.block_time).with_context(|| format!("row {row}"))?,
                from_address: line.from_address.to_lowercase(),
                to_address: line
                    .to_address
                    .filter(|a| !a.is_empty())
                    .map(|a| a.to_lowercase()),
                value_eth: line.value_eth,
                is_contract_call: matches!(
                    line.is_contract_call.to_lowercase().as_str(),
                    "true" | "1"
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "tx_hash,block_time,from_address,to_address,value_eth,is_contract_call\n";

    #[test]
    fn reads_both_time_formats() {
        let text = format!(
            "{HEAD}0xA,2026-01-17T10:00:00Z,0xF,0xT,0.5,false\n0xB,2026-01-17 10:00:00.000 UTC,0xF,,0,true\n"
        );
        let found = read_csv(text.as_bytes()).unwrap();
        assert_eq!(found[0].block_time, found[1].block_time);
        assert_eq!(found[0].from_address, "0xf");
        assert_eq!(found[1].to_address, None);
        assert!(found[1].is_contract_call);
    }

    #[test]
    fn a_bad_row_is_named() {
        let error =
            read_csv(format!("{HEAD}0xA,yesterday,0xF,0xT,1,false\n").as_bytes()).unwrap_err();
        assert!(format!("{error:#}").contains("row 2"));
    }
}
