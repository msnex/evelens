# Spec Delta

## ADDED Requirements

### Requirement: 按新列名保存告警 flow 统计

系统 SHALL 在新建 `eve_alert_log` 表时使用 `flow_ts_pkts UInt64 DEFAULT 0`、`flow_tc_pkts UInt64 DEFAULT 0`、`flow_ts_bytes UInt64 DEFAULT 0`、`flow_tc_bytes UInt64 DEFAULT 0` 替代旧的 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes` 列，并从 Eve Header 顶层 `flow.pkts_toserver`、`flow.pkts_toclient`、`flow.bytes_toserver`、`flow.bytes_toclient` 读取值；`flow` 缺失时四列写 0，所有列均不使用 `Nullable`。

#### Scenario: 保存 flow 统计

- **WHEN** 收到顶层 `flow` 含 `pkts_toserver`、`pkts_toclient`、`bytes_toserver`、`bytes_toclient` 的 alert 事件
- **THEN** `flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes` 分别等于对应的 `flow.*` 值

#### Scenario: flow 缺失

- **WHEN** 收到没有 `flow` 对象的 alert 事件
- **THEN** 四个 `flow_*` 列均为 0

#### Scenario: 新建表只包含新 flow 列名

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_alert_log` 包含四个 `flow_*` 列且不包含 `ts_pkts`、`tc_pkts`、`ts_bytes`、`tc_bytes`

### Requirement: 保存告警 HTTP 元数据

系统 SHALL 在新建 `eve_alert_log` 表时定义 `http_hostname String DEFAULT ''`、`http_user_agent String DEFAULT ''`、`http_content_type String DEFAULT ''`，并分别从 `http.hostname`、`http.http_user_agent`、`http.http_content_type` 读取；对应字段或 `http` 对象缺失时写入空字符串。

#### Scenario: 保存 HTTP 元数据

- **WHEN** 收到 `http.hostname`、`http.http_user_agent`、`http.http_content_type` 均有值的 alert 事件
- **THEN** `http_hostname`、`http_user_agent`、`http_content_type` 分别等于这三个输入值

#### Scenario: HTTP 元数据缺失

- **WHEN** 收到没有 `http` 对象或缺少上述字段的 alert 事件
- **THEN** 对应的 HTTP 元数据列为空字符串

#### Scenario: 新建表包含 HTTP 元数据列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_alert_log` 包含 `http_hostname`、`http_user_agent`、`http_content_type` 三列且均不使用 `Nullable`
