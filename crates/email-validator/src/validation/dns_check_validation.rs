//! Validation that the domain has DNS records that take mail.
//!
//! The records come from a [`DnsGetRecord`]: with feature `dns`,
//! `DnsGetRecordWrapper` asks the system's DNS servers as PHP's
//! `dns_get_record()` does (`DnsCheckValidation::default()`); upstream's
//! tests give their own.
//!
//! Upstream: egulias/email-validator src/Validation/DNSCheckValidation.php src/Validation/DNSRecords.php

use std::fmt;

use crate::email_lexer::EmailLexer;
use crate::php::{self, Warnings};
use crate::result::{InvalidEmail, Reason};
use crate::validation::EmailValidation;
#[cfg(feature = "dns")]
use crate::validation::dns_get_record_wrapper::DnsGetRecordWrapper;
use crate::warning::Warning;

/// PHP's `DNS_A`.
pub const DNS_A: i64 = 1;
/// PHP's `DNS_MX`.
pub const DNS_MX: i64 = 16_384;
/// PHP's `DNS_AAAA`.
pub const DNS_AAAA: i64 = 134_217_728;

/// `DNSCheckValidation::RESERVED_DNS_TOP_LEVEL_NAMES`.
pub const RESERVED_DNS_TOP_LEVEL_NAMES: [&str; 11] = [
    // Reserved Top Level DNS Names
    "test",
    "example",
    "invalid",
    "localhost",
    // mDNS
    "local",
    // Private DNS Namespaces
    "intranet",
    "internal",
    "private",
    "corp",
    "home",
    "lan",
];

/// One record of `dns_get_record()`: its keys and values (`host`, `type`,
/// `target`, ...).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DnsRecord(pub Vec<(String, String)>);

impl DnsRecord {
    /// `$record[$key]`, if set.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.as_str())
    }
}

/// `DNSRecords`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DnsRecords {
    records: Vec<DnsRecord>,
    error: bool,
}

impl DnsRecords {
    /// `new DNSRecords($records, $error)`.
    #[must_use]
    pub const fn new(records: Vec<DnsRecord>, error: bool) -> Self {
        Self { records, error }
    }

    /// `getRecords()`.
    #[must_use]
    pub fn get_records(&self) -> &[DnsRecord] {
        &self.records
    }

    /// `withError()`.
    #[must_use]
    pub const fn with_error(&self) -> bool {
        self.error
    }
}

/// `DNSGetRecordWrapper::getRecords($host, $type)`: the records of the
/// host, `$type` being PHP's `DNS_*` bits.
pub trait DnsGetRecord {
    /// `getRecords($host, $type)`.
    fn get_records(&self, host: &str, type_: i64) -> DnsRecords;
}

/// `DNSCheckValidation`: the domain must have a DNS record that accepts mail
/// (MX, or A and AAAA).
pub struct DnsCheckValidation {
    warnings: Warnings,
    error: Option<InvalidEmail>,
    mx_records: Vec<DnsRecord>,
    dns_get_record: Box<dyn DnsGetRecord>,
}

impl fmt::Debug for DnsCheckValidation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DnsCheckValidation")
            .field("warnings", &self.warnings)
            .field("error", &self.error)
            .field("mx_records", &self.mx_records)
            .finish_non_exhaustive()
    }
}

impl DnsCheckValidation {
    /// `new DNSCheckValidation($dnsGetRecord)`.
    #[must_use]
    pub fn new(dns_get_record: Box<dyn DnsGetRecord>) -> Self {
        Self {
            warnings: Warnings::new(),
            error: None,
            mx_records: Vec::new(),
            dns_get_record,
        }
    }

    /// `checkDns($host)`.
    fn check_dns(&mut self, host: &[u8]) -> bool {
        let ascii = php::idn_to_ascii(host).unwrap_or_default();
        let host = ascii.trim_end_matches('.');

        let mut host_parts: Vec<&str> = host.split('.').collect();

        let Some(last) = host_parts.pop() else {
            return false;
        };
        let mut host = last.to_owned();
        while let Some(part) = host_parts.pop() {
            host = format!("{part}.{host}");

            if self.validate_dns_records(&host) {
                return true;
            }
        }

        false
    }

    /// `validateDnsRecords($host)`.
    fn validate_dns_records(&mut self, host: &str) -> bool {
        let dns_records_result = self.dns_get_record.get_records(host, DNS_A + DNS_MX);

        if dns_records_result.with_error() {
            self.error = Some(InvalidEmail::new(Reason::UnableToGetDnsRecord, ""));
            return false;
        }

        let mut dns_records = dns_records_result.get_records().to_vec();

        // Combined check for A+MX+AAAA can fail with SERVFAIL, even in the
        // presence of valid A/MX records
        let aaaa_records_result = self.dns_get_record.get_records(host, DNS_AAAA);

        if !aaaa_records_result.with_error() {
            dns_records.extend_from_slice(aaaa_records_result.get_records());
        }

        // No MX, A or AAAA DNS records
        if dns_records.is_empty() {
            self.error = Some(InvalidEmail::new(Reason::NoDnsRecord, ""));
            return false;
        }

        // A "Null MX" record only means that the domain accepts no mail when
        // the domain has no other MX record
        // (https://tools.ietf.org/html/rfc7505#section-3)
        let is_mx = |record: &DnsRecord| record.get("type") == Some("MX");
        if dns_records
            .iter()
            .any(|record| is_mx(record) && !is_null_mx_record(record))
        {
            dns_records.retain(|record| !is_mx(record) || !is_null_mx_record(record));
        }

        // For each DNS record
        for dns_record in dns_records {
            if !self.validate_mx_record(dns_record) {
                // No MX records (fallback to A or AAAA records)
                if self.mx_records.is_empty() {
                    self.warnings.add(Warning::NoDnsMxRecord);
                }
                return false;
            }
        }

        true
    }

    /// `validateMxRecord($dnsRecord)`.
    fn validate_mx_record(&mut self, dns_record: DnsRecord) -> bool {
        let Some(type_) = dns_record.get("type") else {
            self.error = Some(InvalidEmail::new(Reason::NoDnsRecord, ""));
            return false;
        };

        if type_ != "MX" {
            return true;
        }

        // "Null MX" record indicates the domain accepts no mail
        // (https://tools.ietf.org/html/rfc7505)
        if is_null_mx_record(&dns_record) {
            self.error = Some(InvalidEmail::new(Reason::DomainAcceptsNoMail, ""));
            return false;
        }

        self.mx_records.push(dns_record);

        true
    }
}

/// `isNullMxRecord($dnsRecord)`.
fn is_null_mx_record(dns_record: &DnsRecord) -> bool {
    let target = dns_record.get("target").unwrap_or_default();
    target.is_empty() || target == "0" || target == "."
}

#[cfg(feature = "dns")]
impl Default for DnsCheckValidation {
    /// `new DNSCheckValidation()`: the system's DNS servers.
    fn default() -> Self {
        Self::new(Box::new(DnsGetRecordWrapper::new()))
    }
}

impl EmailValidation for DnsCheckValidation {
    fn is_valid(&mut self, email: &[u8], _lexer: &mut EmailLexer) -> bool {
        // use the input to check DNS if we cannot extract something similar
        // to a domain
        let host = email
            .iter()
            .rposition(|byte| *byte == b'@')
            .map_or(email, |last_at_pos| &email[last_at_pos + 1..]);

        // Get the domain parts
        let host_parts: Vec<&[u8]> = host.split(|byte| *byte == b'.').collect();

        let is_local_domain = host_parts.len() <= 1;
        let is_reserved_top_level = host_parts.last().is_some_and(|last| {
            RESERVED_DNS_TOP_LEVEL_NAMES
                .iter()
                .any(|name| name.as_bytes() == *last)
        });

        // Exclude reserved top level DNS names
        if is_local_domain || is_reserved_top_level {
            self.error = Some(InvalidEmail::new(Reason::LocalOrReservedDomain, host));
            return false;
        }

        self.check_dns(host)
    }

    fn get_error(&self) -> Option<InvalidEmail> {
        self.error.clone()
    }

    fn get_warnings(&self) -> Warnings {
        self.warnings.clone()
    }
}
