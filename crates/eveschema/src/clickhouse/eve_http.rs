use crate::clickhouse::eve_alert::TX_ID_MISSING;
use crate::eve::{EveJsonSchema, parse_eve_timestamp};
use crate::util::clickhouse_uuid;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

pub const EVE_HTTP_SCHEMA_CREATE_SQL: &str = concat!(
    "CREATE TABLE IF NOT EXISTS eve_http_log (",
    " id UUID,",
    " timestamp DateTime64(6, 'UTC'),",
    " flow_id UInt64 DEFAULT 0,",
    " in_iface LowCardinality(String) DEFAULT '',",
    " host LowCardinality(String) DEFAULT '',",
    " src_mac String DEFAULT '',",
    " dst_mac String DEFAULT '',",
    " vlan Array(UInt16) DEFAULT [],",
    " src_ip String DEFAULT '',",
    " src_port UInt16 DEFAULT 0,",
    " dst_ip String DEFAULT '',",
    " dst_port UInt16 DEFAULT 0,",
    " proto LowCardinality(String) DEFAULT '',",
    " pkt_src LowCardinality(String) DEFAULT '',",
    " tx_id UInt64 DEFAULT 18446744073709551615,",
    " method LowCardinality(String) DEFAULT '',",
    " hostname String DEFAULT '',",
    " url String DEFAULT '',",
    " user_agent String DEFAULT '',",
    " protocol LowCardinality(String) DEFAULT '',",
    " status UInt16 DEFAULT 0,",
    " content_type String DEFAULT '',",
    " xff String DEFAULT '',",
    " req_hdr String DEFAULT '',",
    " resp_hdr String DEFAULT '',",
    " req_body String DEFAULT '',",
    " resp_body String DEFAULT '',",
    " resp_line String DEFAULT '',",
    " flow_ts_pkts UInt64 DEFAULT 0,",
    " flow_tc_pkts UInt64 DEFAULT 0,",
    " flow_ts_bytes UInt64 DEFAULT 0,",
    " flow_tc_bytes UInt64 DEFAULT 0",
    ") ENGINE = MergeTree() ",
    "PARTITION BY toStartOfMonth(timestamp) ",
    "ORDER BY (timestamp, src_ip, dst_ip) ",
    "TTL toDateTime(timestamp) + INTERVAL 180 DAY DELETE"
);

#[derive(Debug, Clone, Serialize, Deserialize, clickhouse::Row)]
pub struct EveHttpSchema {
    #[serde(with = "clickhouse_uuid")]
    pub id: Uuid,
    #[serde(with = "clickhouse::serde::time::datetime64::micros")]
    pub timestamp: OffsetDateTime,
    pub flow_id: u64,
    pub in_iface: String,
    pub host: String,
    pub src_mac: String,
    pub dst_mac: String,
    pub vlan: Vec<u16>,
    pub src_ip: String,
    pub src_port: u16,
    pub dst_ip: String,
    pub dst_port: u16,
    pub proto: String,
    pub pkt_src: String,
    pub tx_id: u64,
    pub method: String,
    pub hostname: String,
    pub url: String,
    pub user_agent: String,
    pub protocol: String,
    pub status: u16,
    pub content_type: String,
    pub xff: String,
    pub req_hdr: String,
    pub resp_hdr: String,
    pub req_body: String,
    pub resp_body: String,
    pub resp_line: String,
    pub flow_ts_pkts: u64,
    pub flow_tc_pkts: u64,
    pub flow_ts_bytes: u64,
    pub flow_tc_bytes: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum EveHttpSchemaError {
    #[error("invalid EVE timestamp: {0}")]
    InvalidTimestamp(time::error::Parse),
}

impl TryFrom<EveJsonSchema> for EveHttpSchema {
    type Error = EveHttpSchemaError;

    fn try_from(eve: EveJsonSchema) -> Result<Self, Self::Error> {
        let timestamp =
            parse_eve_timestamp(&eve.timestamp).map_err(EveHttpSchemaError::InvalidTimestamp)?;

        let EveJsonSchema {
            flow_id,
            in_iface,
            vlan,
            src_ip,
            src_port,
            dest_ip,
            dest_port,
            proto,
            pkt_src,
            ether,
            tx_id,
            host,
            http,
            flow,
            ..
        } = eve;

        let (src_mac, dst_mac) = match ether {
            Some(ether) => (
                ether.src_mac.unwrap_or_default(),
                ether.dest_mac.unwrap_or_default(),
            ),
            None => (String::new(), String::new()),
        };

        let (
            method,
            hostname,
            url,
            user_agent,
            protocol,
            status,
            content_type,
            xff,
            req_hdr,
            resp_hdr,
            req_body,
            resp_body,
            resp_line,
        ) = match http {
            Some(http) => (
                http.http_method.unwrap_or_default(),
                http.hostname.unwrap_or_default(),
                http.url.unwrap_or_default(),
                http.http_user_agent.unwrap_or_default(),
                http.protocol.unwrap_or_default(),
                http.status.unwrap_or_default(),
                http.http_content_type.unwrap_or_default(),
                http.xff.unwrap_or_default(),
                http.http_request_header.unwrap_or_default(),
                http.http_response_header.unwrap_or_default(),
                http.http_request_body.unwrap_or_default(),
                http.http_response_body.unwrap_or_default(),
                http.http_response_line.unwrap_or_default(),
            ),
            None => (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                0,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };

        let (flow_ts_pkts, flow_tc_pkts, flow_ts_bytes, flow_tc_bytes) = match flow {
            Some(flow) => (
                flow.pkts_toserver,
                flow.pkts_toclient,
                flow.bytes_toserver,
                flow.bytes_toclient,
            ),
            None => (0, 0, 0, 0),
        };

        Ok(Self {
            id: Uuid::now_v7(),
            timestamp,
            flow_id: flow_id.unwrap_or(0),
            in_iface: in_iface.unwrap_or_default(),
            host: host.unwrap_or_default(),
            src_mac,
            dst_mac,
            vlan: vlan.unwrap_or_default(),
            src_ip: src_ip.unwrap_or_default(),
            src_port: src_port.unwrap_or(0),
            dst_ip: dest_ip.unwrap_or_default(),
            dst_port: dest_port.unwrap_or(0),
            proto: proto.unwrap_or_default(),
            pkt_src,
            tx_id: tx_id.unwrap_or(TX_ID_MISSING),
            method,
            hostname,
            url,
            user_agent,
            protocol,
            status,
            content_type,
            xff,
            req_hdr,
            resp_hdr,
            req_body,
            resp_body,
            resp_line,
            flow_ts_pkts,
            flow_tc_pkts,
            flow_ts_bytes,
            flow_tc_bytes,
        })
    }
}
