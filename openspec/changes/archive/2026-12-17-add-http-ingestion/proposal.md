# Proposal

## Why

Suricata 会产生 `event_type` 为 `http` 的 HTTP 会话事件，但目前 `evelog` 只消费 alert 事件，HTTP 请求与响应数据没有被解析和保存。为后续 HTTP 会话查询与展示保留原始数据，本次将 HTTP 事件写入 ClickHouse 表 `eve_http_log`。

## What Changes

- 解析 `event_type = "http"` 的 EVE 事件，按 `docs/schemas/eve_http.md` 映射字段并写入新表 `eve_http_log`。
- 在 `EveJsonSchema` 的 `Http` 结构中补充 `xff` 字段，只读取 `http.xff`；顶层 `xff` 不读取。
- 新增 ClickHouse 表 `eve_http_log`，包含 EVE Header 的公共字段（不含 `icmp_type`、`icmp_code`）以及 HTTP 字段：`method`、`url`、`protocol`、`status`、`xff`、`req_hdr`、`resp_hdr`、`req_body`、`resp_body`、`resp_line`。
- 每条 HTTP 事件写入一行，按 `tx_id` 关联同一事务；不合并或去重。字段缺失时写入空字符串或 0，`tx_id` 缺失时使用 `u64::MAX`。
- `req_hdr`、`resp_hdr`、`req_body`、`resp_body` 按 EVE 原始字符串保存，不解码 Base64。
- 表沿用现有告警表的约定：`MergeTree`、按月分区、180 天 TTL；排序键为 `(timestamp, src_ip, dst_ip)`。
- **BREAKING**：不提供数据迁移；沿用 `CREATE TABLE IF NOT EXISTS`，已有 `eve_http_log` 表不会自动修改结构。
- 明确不做：HTTP 查询接口、前端展示、导出、已有表迁移、按事务合并/去重、Base64 解码。

## Capabilities

### New Capabilities

- `http-ingestion`: 将 Suricata EVE HTTP 事件解析并写入 ClickHouse `eve_http_log`，定义字段映射、缺省值、原始数据保存约定和表结构。

### Modified Capabilities

无。

## Impact

- 代码：[crates/eveschema/src/eve.rs](../../../crates/eveschema/src/eve.rs) 的 `Http` 结构；新增 [crates/eveschema/src/clickhouse/eve_http.rs](../../../crates/eveschema/src/clickhouse/eve_http.rs) 并在 `clickhouse.rs` 注册模块；[evelog/src/source/event.rs](../../../evelog/src/source/event.rs) 增加 HTTP 事件路由；[evelog/src/database/clickhouse.rs](../../../evelog/src/database/clickhouse.rs) 增加 HTTP 批量写入和建表。
- 数据库：新增 `eve_http_log` 表；不新增 `ALTER TABLE`。
- `console`、`web` 不变。
