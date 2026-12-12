//! `DNSGetRecordWrapper`: the records of a host from the system's DNS
//! servers, as PHP's `dns_get_record($host, $type)` gives them.
//!
//! PHP asks one question per type in `$type` (A before MX before AAAA)
//! and keeps the answers of that type. A name that does not exist or has
//! no record of the type adds nothing; any other failure is PHP's warning,
//! which upstream turns into `new DNSRecords([], true)`. A record is
//! `host`, `class`, `ttl` and `type`, then `ip` (A), `pri` and `target`
//! (MX) or `ipv6` (AAAA). The questions go through hickory-resolver with
//! the system's configuration (`/etc/resolv.conf`, or Windows' own).
//!
//! Upstream: egulias/email-validator src/Validation/DNSGetRecordWrapper.php

use hickory_resolver::TokioResolver;
use hickory_resolver::net::{DnsError, NetError};
use hickory_resolver::proto::rr::{RData, Record, RecordType};
use tokio::runtime::Builder;

use crate::validation::dns_check_validation::{
    DNS_A, DNS_AAAA, DNS_MX, DnsGetRecord, DnsRecord, DnsRecords,
};

/// `new DNSGetRecordWrapper()`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DnsGetRecordWrapper;

impl DnsGetRecordWrapper {
    /// `new DNSGetRecordWrapper()`.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

/// A record as `dns_get_record()` writes it, or `None` for a type it
/// does not ask for.
fn php_record(record: &Record) -> Option<DnsRecord> {
    let host = record.name.to_string();
    let mut fields = vec![
        ("host".to_owned(), host.trim_end_matches('.').to_owned()),
        ("class".to_owned(), "IN".to_owned()),
        ("ttl".to_owned(), record.ttl.to_string()),
    ];
    match &record.data {
        RData::A(a) => {
            fields.push(("type".to_owned(), "A".to_owned()));
            fields.push(("ip".to_owned(), a.0.to_string()));
        }
        RData::MX(mx) => {
            fields.push(("type".to_owned(), "MX".to_owned()));
            fields.push(("pri".to_owned(), mx.preference.to_string()));
            let target = mx.exchange.to_string();
            // PHP writes the root name `.` (a null MX) as ''
            fields.push(("target".to_owned(), target.trim_end_matches('.').to_owned()));
        }
        RData::AAAA(aaaa) => {
            fields.push(("type".to_owned(), "AAAA".to_owned()));
            fields.push(("ipv6".to_owned(), aaaa.0.to_string()));
        }
        _ => return None,
    }
    Some(DnsRecord(fields))
}

impl DnsGetRecord for DnsGetRecordWrapper {
    fn get_records(&self, host: &str, type_: i64) -> DnsRecords {
        let failed = DnsRecords::new(Vec::new(), true);
        let Ok(runtime) = Builder::new_current_thread().enable_all().build() else {
            return failed;
        };
        let Ok(builder) = TokioResolver::builder_tokio() else {
            return failed;
        };
        let Ok(resolver) = builder.build() else {
            return failed;
        };

        let mut records = Vec::new();
        for (bit, record_type) in [
            (DNS_A, RecordType::A),
            (DNS_MX, RecordType::MX),
            (DNS_AAAA, RecordType::AAAA),
        ] {
            if type_ & bit == 0 {
                continue;
            }
            match runtime.block_on(resolver.lookup(host, record_type)) {
                Ok(lookup) => records.extend(
                    lookup
                        .answers()
                        .iter()
                        .filter(|record| record.record_type() == record_type)
                        .filter_map(php_record),
                ),
                // NXDOMAIN, or no record of the type
                Err(NetError::Dns(DnsError::NoRecordsFound(_))) => {}
                Err(_) => return failed,
            }
        }

        DnsRecords::new(records, false)
    }
}
