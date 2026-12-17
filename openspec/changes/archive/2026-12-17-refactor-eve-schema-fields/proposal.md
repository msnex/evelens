# Proposal

## Why

最新 schema 文档把 `flow.*` 四个字段移入 Eve Header，并为 alert 和 http schema 增加了 HTTP 元数据字段。当前代码仍把 flow 列命名为 `ts_pkts` 等，且未解析或保存新增的 HTTP 字段；需要按最新文档重构，使解析结构、ClickHouse 表结构、console API 与 web 字段名保持一致。

## What Changes

- 在 `EveJsonSchema` 的 `Http` 结构中新增 `hostname`、`http_user_agent`、`http_content_type` 三个可选字段。
- `eve_alert_log` 的 flow 统计列从 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes` 改名为 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`，并新增 `http_hostname`、`http_user_agent`、`http_content_type` 三列。
- `eve_http_log` 新增 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes` 四列，以及 `hostname`、`user_agent`、`content_type` 三列；`hostname` 只取 `http.hostname`，与 header 的 `host`（探针 Host）保持独立。
- 所有新增字符串列缺失时写入空字符串，flow 统计列缺失时写入 0；flow 值仍从 Eve Header 顶层的 `flow` 对象读取，不在 alert/http 各自的对象中重复定义。
- **BREAKING**：告警查询、API 响应、导出字段和 web 展示字段中的 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes` 同步改为 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`，不提供旧字段别名。
- **BREAKING**：不提供数据迁移和 `ALTER TABLE`；已有 `eve_alert_log` 和 `eve_http_log` 表保持原结构，需要手动删除后按新 DDL 重建。
- 明确不做：在告警详情、查询 API 或导出中新增 `http_hostname`、`http_user_agent`、`http_content_type` 的展示（本次只做入库）；不扩展 HTTP 会话查询 API/界面。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `alert-ingestion`: 告警 flow 统计列改名为 `flow_*`，并新增三个告警 HTTP 元数据列及其字段映射和缺省值。
- `http-ingestion`: HTTP 公共字段增加四个 `flow_*` 列，HTTP 字段增加 `hostname`、`user_agent`、`content_type`，并定义字段映射、缺省值及 `hostname` 与 `host` 的区分。

## Impact

- 代码：[crates/eveschema/src/eve.rs](../../../crates/eveschema/src/eve.rs)、[crates/eveschema/src/clickhouse/eve_alert.rs](../../../crates/eveschema/src/clickhouse/eve_alert.rs)、[crates/eveschema/src/clickhouse/eve_http.rs](../../../crates/eveschema/src/clickhouse/eve_http.rs)。
- 查询与前端：[console/src/alert/service.rs](../../../console/src/alert/service.rs)、[console/src/alert/model.rs](../../../console/src/alert/model.rs)、[console/src/alert/export.rs](../../../console/src/alert/export.rs)，以及 `web` 的告警类型、导出字段、详情展示和 fixture。
- 数据库：`eve_alert_log` 与 `eve_http_log` 结构变化，不提供迁移；已有表需重建。
- 文档：[docs/schemas/eve_header.md](../../../docs/schemas/eve_header.md)、[docs/schemas/eve_alert.md](../../../docs/schemas/eve_alert.md)、[docs/schemas/eve_http.md](../../../docs/schemas/eve_http.md) 已按最新约定更新。
- 验证：不新增代码内测试，使用真实 Valkey 事件和重建后的 ClickHouse 表验证写入闭环。
