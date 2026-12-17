# Spec Delta

## MODIFIED Requirements

### Requirement: 表公共字段与类型

系统 SHALL 在新建 `eve_http_log` 表时定义公共列：`id UUID`、`timestamp DateTime64(6, 'UTC')`、`flow_id UInt64`、`in_iface LowCardinality(String)`、`host LowCardinality(String)`、`src_mac String`、`dst_mac String`、`vlan Array(UInt16)`、`src_ip String`、`src_port UInt16`、`dst_ip String`、`dst_port UInt16`、`proto LowCardinality(String)`、`pkt_src LowCardinality(String)`、`tx_id UInt64`、`flow_ts_pkts UInt64 DEFAULT 0`、`flow_tc_pkts UInt64 DEFAULT 0`、`flow_ts_bytes UInt64 DEFAULT 0`、`flow_tc_bytes UInt64 DEFAULT 0`。

#### Scenario: 新建表包含公共列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_http_log` 包含上述公共列及对应类型

### Requirement: 表 HTTP 字段与类型

系统 SHALL 在新建 `eve_http_log` 表时定义 HTTP 列：`method LowCardinality(String)`、`hostname String`、`url String`、`user_agent String`、`protocol LowCardinality(String)`、`status UInt16`、`content_type String`、`xff String`、`req_hdr String`、`resp_hdr String`、`req_body String`、`resp_body String`、`resp_line String`。表中 SHALL NOT 包含 `icmp_type` 和 `icmp_code` 列。

#### Scenario: 新建表包含 HTTP 列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_http_log` 包含上述 HTTP 列及对应类型

#### Scenario: 不包含 ICMP 列

- **WHEN** 检查新建 `eve_http_log` 表的列
- **THEN** 表中不存在 `icmp_type` 和 `icmp_code`

### Requirement: HTTP 字段映射

系统 SHALL 将 HTTP 字段映射为：`method` 取 `http.http_method`，`hostname` 取 `http.hostname`，`url` 取 `http.url`，`user_agent` 取 `http.http_user_agent`，`protocol` 取 `http.protocol`，`status` 取 `http.status`，`content_type` 取 `http.http_content_type`，`req_hdr` 取 `http.http_request_header`，`resp_hdr` 取 `http.http_response_header`，`req_body` 取 `http.http_request_body`，`resp_body` 取 `http.http_response_body`，`resp_line` 取 `http.http_response_line`。

#### Scenario: HTTP 字段完整

- **WHEN** 收到包含完整 `http` 对象的 HTTP 事件
- **THEN** 各列值与对应的 `http.*` 输入字段一致

#### Scenario: HTTP 元数据映射

- **WHEN** 事件中的 `http.hostname`、`http.http_user_agent`、`http.http_content_type` 分别为 `example.test`、`verify-agent`、`text/plain`
- **THEN** `hostname`、`user_agent`、`content_type` 列分别保存这三个值

## ADDED Requirements

### Requirement: 保存 HTTP flow 统计

系统 SHALL 从 Eve Header 顶层 `flow.pkts_toserver`、`flow.pkts_toclient`、`flow.bytes_toserver`、`flow.bytes_toclient` 分别写入 `eve_http_log.flow_ts_pkts`、`flow_tc_pkts`、`flow_ts_bytes`、`flow_tc_bytes`；`flow` 对象缺失时四列写 0。

#### Scenario: 保存 flow 统计

- **WHEN** 收到顶层 `flow` 含四个统计字段的 HTTP 事件
- **THEN** 四个 `flow_*` 列分别等于对应的 `flow.*` 值

#### Scenario: flow 缺失

- **WHEN** 收到没有 `flow` 对象的 HTTP 事件
- **THEN** 四个 `flow_*` 列均为 0

### Requirement: 区分 HTTP hostname 与探针 host

系统 SHALL 将 `http.hostname` 只写入 `eve_http_log.hostname`，将 Eve Header 顶层 `host` 只写入 `eve_http_log.host`；任一字段缺失时对应列写空字符串，不互相回退。

#### Scenario: 两者同时存在

- **WHEN** 事件同时包含顶层 `host` 和 `http.hostname`
- **THEN** `host` 列保存顶层 `host`，`hostname` 列保存 `http.hostname`

#### Scenario: http.hostname 缺失

- **WHEN** 事件有顶层 `host` 但没有 `http.hostname`
- **THEN** `host` 列保存顶层 `host`，`hostname` 列为空字符串

#### Scenario: 顶层 host 缺失

- **WHEN** 事件有 `http.hostname` 但没有顶层 `host`
- **THEN** `hostname` 列保存 `http.hostname`，`host` 列为空字符串
