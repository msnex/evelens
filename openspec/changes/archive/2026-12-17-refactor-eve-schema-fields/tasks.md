# Tasks

## 1. EVE 解析字段

- [x] 1.1 在 `crates/eveschema/src/eve.rs` 的 `Http` 结构中增加 `hostname`、`http_user_agent`、`http_content_type` 三个 `Option<String>` 字段；用 `cargo check -p eveschema` 验证编译通过。

## 2. 告警表与行结构重构

- [x] 2.1 在 `crates/eveschema/src/clickhouse/eve_alert.rs` 中把 flow 列从 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes` 改名为 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`，并新增 `http_hostname String DEFAULT ''`、`http_user_agent String DEFAULT ''`、`http_content_type String DEFAULT ''`；同步修改 `EveAlertSchema` 字段和 `TryFrom<EveJsonSchema>` 映射，缺失写空字符串/0；用 `cargo check -p eveschema` 验证编译通过，并确认 DDL 不含旧 `ts_*` 列。

## 3. HTTP 表与行结构重构

- [x] 3.1 在 `crates/eveschema/src/clickhouse/eve_http.rs` 中新增 `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`（`UInt64 DEFAULT 0`）和 `hostname`、`user_agent`、`content_type`（`String DEFAULT ''`）列，同步增加行字段和 `TryFrom` 映射；`hostname` 只取 `http.hostname`，`host` 只取 header 顶层 `host`，两者不互相回退；用 `cargo check -p eveschema` 验证编译通过。

## 4. Console 与 Web 字段同步

- [x] 4.1 在 `console/src/alert/service.rs`、`console/src/alert/model.rs`、`console/src/alert/export.rs` 中把告警 flow 字段从 `ts_pkts` 等改为 `flow_ts_pkts` 等，不保留旧别名；用 `cargo check -p console` 验证编译通过。
- [x] 4.2 在 `web/src/types/alert.ts`、`web/src/pages/alert-log/export.ts`、`web/src/pages/alert-log/AlertDetailDrawer.tsx`、`web/tests/e2e/fixtures/alerts.ts` 中同步改为 `flow_ts_pkts` 等新字段名；用 `pnpm --prefix web build` 与 `pnpm --prefix web test:unit` 验证前端构建和现有测试通过，并确认 `web/src` 中无旧 `ts_pkts` 等引用。

## 5. 集成验证

- [x] 5.1 删除本地旧的 `eve_alert_log`、`eve_http_log` 表后，用真实 Valkey 数据跑通写入闭环：构造含 flow 统计、三个新 HTTP 字段、`http.hostname` 与顶层 `host` 同时存在以及缺失字段的 alert/http 事件，写入独立 Valkey key 和临时配置后启动 `evelog`；通过 ClickHouse 查询两张表，校验新列值、缺省值、旧 `ts_*` 列不存在、`hostname`/`host` 分离；完成后清理临时配置、Valkey 验证 key 和验证行。
- [x] 5.2 运行 `cargo test --workspace --all-targets`、`cargo clippy --workspace --all-targets` 与 `cargo fmt --all --check`，确认全部通过；确认未新增 Rust 单元测试或测试辅助代码。
- [x] 5.3 运行 `git diff --stat` 与 `git status --short`，确认功能改动只涉及 `crates/eveschema/src/eve.rs`、`crates/eveschema/src/clickhouse/eve_alert.rs`、`crates/eveschema/src/clickhouse/eve_http.rs`、`console/src/alert/service.rs`、`console/src/alert/model.rs`、`console/src/alert/export.rs`、`web/src/types/alert.ts`、`web/src/pages/alert-log/export.ts`、`web/src/pages/alert-log/AlertDetailDrawer.tsx` 和 `web/tests/e2e/fixtures/alerts.ts`，且没有新增迁移或 `ALTER TABLE` 逻辑。

## Workflow follow-up

- 实现并验证通过后，按需要归档该 change。
