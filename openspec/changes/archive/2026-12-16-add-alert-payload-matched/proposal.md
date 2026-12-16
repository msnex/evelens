# Proposal

## Why

Suricata 告警事件中的 `payload`（触发告警的原始报文，Base64）和 `alert.matched`（规则匹配片段数组）目前没有被解析，也没有对应的 ClickHouse 列，导致告警详情无法还原触发上下文。本次只补齐这两个字段的采集与入库，为后续展示和查询保留数据。

## What Changes

- 在 EVE 告警解析结构中新增顶层 `payload` 字段和 `alert.matched` 对象数组（`buffer`、`transforms`、`offset`、`length`、`data`）。
- 在 ClickHouse 表 `eve_alert_log` 中新增：
  - `payload String DEFAULT ''`，按 EVE 原始 Base64 字符串保存。
  - `matched Array(Tuple(LowCardinality(String), Array(LowCardinality(String)), UInt64, UInt32, String)) DEFAULT []`，元组字段按 `buffer`、`transforms`、`offset`、`length`、`data` 顺序位置对应。
- EVE 中缺失的可选字段使用默认值：`payload` 为 `''`，`matched` 为 `[]`，`matched.buffer` 为 `''`，`matched.transforms` 为 `[]`。
- **BREAKING**：不提供向前兼容和数据迁移；只更新 `CREATE TABLE IF NOT EXISTS` 语句，已有 `eve_alert_log` 表不会自动新增列，需要重建表。
- 明确不做：ClickHouse 索引或排序键调整、查询与 API、前端展示、CSV 导出、数据回填。

## Capabilities

### New Capabilities

- `alert-ingestion`: 将 Suricata EVE alert 事件解析并写入 ClickHouse，包含 `payload` 与 `alert.matched` 字段及其缺省值约定。

### Modified Capabilities

无。

## Impact

- 代码：[crates/eveschema/src/eve.rs](../../../crates/eveschema/src/eve.rs) 的 EVE JSON 结构；[crates/eveschema/src/clickhouse/eve_alert.rs](../../../crates/eveschema/src/clickhouse/eve_alert.rs) 的建表 SQL、行结构与转换逻辑。
- `evelog` 的建表执行和批量写入流程不变；`console`、`web` 不变。
- 数据库：仅影响新创建的 `eve_alert_log` 表；已有表需手动重建。
