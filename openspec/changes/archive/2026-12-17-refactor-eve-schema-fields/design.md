# Design

## Context

动机与范围见 [proposal.md](./proposal.md)，行为要求见 [specs/alert-ingestion/spec.md](./specs/alert-ingestion/spec.md) 与 [specs/http-ingestion/spec.md](./specs/http-ingestion/spec.md)。最新文档已经确定：

- [eve_header.md](../../../docs/schemas/eve_header.md) 定义四个 `flow_*` 公共列；
- [eve_alert.md](../../../docs/schemas/eve_alert.md) 定义 `http_hostname`、`http_user_agent`、`http_content_type`；
- [eve_http.md](../../../docs/schemas/eve_http.md) 定义 `hostname`、`user_agent`、`content_type`。

当前代码中 `EveJsonSchema` 已有顶层 `Flow` 结构，但 `Http` 缺少三个新字段；`EveAlertSchema` 仍使用 `ts_pkts` 等旧列名；`EveHttpSchema` 没有 flow 列和三个新字段；`console` 与 `web` 仍引用旧的 flow 字段名。

约束：按最新文档重构，不向前兼容；不提供数据迁移；不新增代码内测试代码；新 HTTP 字段只入库，不扩展查询界面。

## Goals / Non-Goals

**Goals:**

- 让 `EveJsonSchema`、`EveAlertSchema`、`EveHttpSchema` 的字段与最新 schema 文档一致。
- `eve_alert_log` 与 `eve_http_log` 使用新的 `flow_*` 列名，并保存新增的三个 HTTP 字段。
- 统一更新 console 与 web 的 flow 字段名，使查询、API 输出、导出和页面展示使用新列名。
- 用真实 Valkey 数据和重建后的 ClickHouse 表验证写入闭环。

**Non-Goals:**

- 不执行 `ALTER TABLE`、数据回填或向前兼容字段别名。
- 不针对新增的三个 HTTP 字段新增告警查询 API、告警详情展示或导出选项。
- 不新增 HTTP 会话查询 API 或界面。
- 不新增 Rust 单元测试或测试辅助代码。
- 不修改已按最新约定更新的 schema 文档。

## Decisions

### 1. 在 HTTP 解析结构中增加三个字段

在 `crates/eveschema/src/eve.rs` 的 `Http` 中增加：

```rust
pub hostname: Option<String>,
pub http_user_agent: Option<String>,
pub http_content_type: Option<String>,
```

serde 使用字段名直接对应 `http` 对象内的 JSON 键：`hostname`、`http_user_agent`、`http_content_type`。字段缺失时为 `None`。`Flow` 结构不需要移动或修改：它已经在 `EveJsonSchema` 顶层，符合 Eve Header 的定义。

### 2. 两张表的字段映射

`EveAlertSchema` 新增三个行字段：`http_hostname`、`http_user_agent`、`http_content_type`，分别取 `http.hostname`、`http.http_user_agent`、`http.http_content_type`，缺失写空字符串。

`EveHttpSchema` 新增三个行字段：`hostname`、`user_agent`、`content_type`，分别取相同的三个 `http.*` 字段，缺失写空字符串。`EveHttpSchema.host` 保持来自 Eve Header 顶层 `host`，不从 `http.hostname` 回退，也不把 `http.hostname` 写入 `host`。

变换时沿用现有 `match http { Some(...) => ..., None => ... }` 模式；新增的字符串列缺省值为空字符串。

### 3. flow 统计统一读取 header，alert 改列名、http 新增列

两个转换都从 `EveJsonSchema.flow` 读取四个统计值；`flow` 为 `None` 时四个值写 0。`EveAlertSchema` 的行字段与 DDL 列从 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes` 改名为 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`；`EveHttpSchema` 同名新增四列。

所有 flow 列类型为 `UInt64 DEFAULT 0`，不使用 `Nullable`。alerts 的旧 `ts_*` 列不再存在于新建表结构中。

### 4. 新列类型与 DDL

在 `EveAlertSchema` 的 `EVE_ALERT_SCHEMA_CREATE_SQL` 中增加：

```sql
http_hostname String DEFAULT '',
http_user_agent String DEFAULT '',
http_content_type String DEFAULT '',
flow_ts_pkts UInt64 DEFAULT 0,
flow_tc_pkts UInt64 DEFAULT 0,
flow_ts_bytes UInt64 DEFAULT 0,
flow_tc_bytes UInt64 DEFAULT 0
```

在 `EveHttpSchema` 的 `EVE_HTTP_SCHEMA_CREATE_SQL` 中增加：

```sql
hostname String DEFAULT '',
user_agent String DEFAULT '',
content_type String DEFAULT '',
flow_ts_pkts UInt64 DEFAULT 0,
flow_tc_pkts UInt64 DEFAULT 0,
flow_ts_bytes UInt64 DEFAULT 0,
flow_tc_bytes UInt64 DEFAULT 0
```

三个新增 HTTP 字符串列使用普通 `String` 而非 `LowCardinality(String)`：文档只声明为 string，且 `user_agent`、`content_type` 的取值分布未知；`hostname` 与现有 `url`、`xff`、请求/响应列一样保持 `String`。`host` 列继续使用 `LowCardinality(String)`，与 `hostname` 分列。

### 5. console 与 web 跟随新 flow 字段名

不保留旧 API 字段名：

- `console/src/alert/service.rs` 的 SELECT 列改为 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`；
- `console/src/alert/model.rs` 的 `AlertRow` 字段改名为 `flow_ts_pkts` 等；
- `console/src/alert/export.rs` 的导出列表达式改为新列名；
- `web/src/types/alert.ts`、`web/src/pages/alert-log/export.ts`、`web/src/pages/alert-log/AlertDetailDrawer.tsx` 以及 `web/tests/e2e/fixtures/alerts.ts` 中的字段名同步改名。

新增的 `http_hostname`、`http_user_agent`、`http_content_type` 不加入 console 的告警 SELECT、模型或 web 导出/详情；它们只在入库阶段填充。显示标签的文案和 i18n key 保持不变，因为含义没有变化。

### 6. 不迁移已有表

沿用 `CREATE TABLE IF NOT EXISTS`，不新增 `ALTER TABLE`。已有表不会自动增加新列或修改列名；实施和验证时需要先删除旧的 `eve_alert_log`、`eve_http_log` 表再按新 DDL 重建。

### 7. 使用真实 Valkey 数据验证

不新增测试代码。实现后：

1. 先删除本地旧表（或使用空数据库），启动 `evelog` 验证新 DDL 建表。
2. 通过独立 Valkey key 写入 alert 和 http 两类真实 EVE JSON，覆盖 flow 统计、三个新 HTTP 字段、`http.hostname` 与顶层 `host` 同时存在、字段缺失等场景。
3. 运行 `evelog`，查询 `eve_alert_log`、`eve_http_log`，核对新列值、缺省值、旧 `ts_*` 列不存在、`hostname`/`host` 分离。
4. 清理临时配置、Valkey key 和验证行。
5. 运行 `cargo test --workspace --all-targets`、`cargo clippy --workspace --all-targets`、`cargo fmt --all --check`；web 侧运行现有构建/测试校验类型与 fixture 改名后仍可用。

## Risks / Trade-offs

- 旧 flow 列名和旧 API 字段名被直接移除 → 依赖 `ts_pkts` 等字段的外部客户端会失效；这是明确接受的不向前兼容行为，发布时需同时更新 console/web。
- 已有 ClickHouse 表不会自动更新 → 采集前必须手动删除并重建表；验证流程显式包含这一步。
- `http.hostname` 与顶部 `host` 容易混淆 → 代码中保持两个独立字段和两个独立列，验证时同时检查两者互不回退。
- 新增三个 HTTP 字段只入库不展示 → 后续若要展示需单独扩展查询 API/界面，不影响本次入库字段。
- 不新增代码内测试 → 回归依赖真实 Valkey 验证流程和现有 workspace 测试；后续改动需重跑该闭环。

## Migration Plan

无数据迁移。部署新版本前先停止 `evelog`，手动删除旧的 `eve_alert_log` 与 `eve_http_log`（是否备份由运维决定），再启动新版本由 `CREATE TABLE IF NOT EXISTS` 创建新表；同时部署更新后的 console 与 web，确保 API 字段名一致。回滚时恢复旧版本代码并重建旧表结构。
