# alert-ingestion Specification

## Purpose

该能力负责从 Suricata EVE alert 事件中解析告警记录并写入 ClickHouse，保留触发告警的原始 payload 和规则匹配片段，供后续查询与展示使用。

## Requirements

### Requirement: 保存告警 payload

系统 SHALL 将 alert 事件顶层的可选字符串字段 `payload` 原样写入 `eve_alert_log.payload`，不对 Base64 内容解码；字段缺失时写入空字符串。

#### Scenario: 告警包含 payload

- **WHEN** 收到包含顶层 `payload` 的 alert 事件
- **THEN** 写入的 `payload` 列值与该字符串完全一致

#### Scenario: 告警缺失 payload

- **WHEN** 收到不包含 `payload` 的 alert 事件
- **THEN** 写入的 `payload` 列值为空字符串

### Requirement: 按顺序保存 alert.matched 匹配片段

系统 SHALL 将可选的 `alert.matched` 对象数组按原顺序保存为 `eve_alert_log.matched`，每个元素保留 `buffer`、`transforms`、`offset`、`length`、`data` 五个字段；`alert.matched` 缺失时保存为空数组。

#### Scenario: 保存多个匹配片段

- **WHEN** 收到 `alert.matched` 含多个对象的 alert 事件
- **THEN** `matched` 列保存同样数量、同样顺序的对象，且每个对象的五个字段值与输入一致

#### Scenario: 匹配片段缺失

- **WHEN** 收到没有 `alert.matched` 字段的 alert 事件
- **THEN** `matched` 列为空数组

### Requirement: 匹配片段的缺省值

`matched` 对象中的可选字段缺失时，系统 SHALL 使用空字符串保存 `buffer`，使用空数组保存 `transforms`。

#### Scenario: buffer 缺失

- **WHEN** `matched` 元素没有 `buffer` 字段
- **THEN** 该元素的 `buffer` 值为空字符串

#### Scenario: transforms 缺失

- **WHEN** `matched` 元素没有 `transforms` 字段
- **THEN** 该元素的 `transforms` 值为空数组

### Requirement: 使用指定的 ClickHouse 列类型

新建 `eve_alert_log` 表时，系统 SHALL 定义 `payload String DEFAULT ''`，并以无名字段的 `Array(Tuple(...))` 保存 `matched`，元组字段按位置依次为 `buffer`、`transforms`、`offset`、`length`、`data`，类型依次为 `LowCardinality(String)`、`Array(LowCardinality(String))`、`UInt64`、`UInt32`、`String`，列默认值为空数组。

#### Scenario: 新建表包含新列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_alert_log` 包含上述定义的 `payload` 与 `matched` 列

### Requirement: 不迁移已有表

此变更 SHALL NOT 为已存在的 `eve_alert_log` 表自动新增或回填列；新列只出现在新建的表结构中。

#### Scenario: 已有表保持不变

- **WHEN** 使用已存在的、不含新列的 `eve_alert_log` 表启动采集
- **THEN** 采集流程不执行修改表结构的操作，新列不会出现在该表中

### Requirement: 不实现其他功能

此变更 SHALL 仅涉及字段解析与写入，不增加针对 `payload` 或 `matched` 的查询接口、筛选、索引、排序键调整、前端展示或导出能力。

#### Scenario: 不增加额外对外功能

- **WHEN** 告警已写入 ClickHouse
- **THEN** 系统不提供读取这两个字段的新 API 或界面，也不改变现有告警查询行为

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
