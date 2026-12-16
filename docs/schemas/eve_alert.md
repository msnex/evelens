# Alert Schema

include [Eve Header](./eve_header.md)

| EveField                  | Type         | Optional | DBField        | Desc   |
| ------------------------- | ------------ | -------- | -------------- | ------ |
| alert.action              | string       | no       | action         |        |
| alert.signature_id        | u32          | no       | signature_id   |        |
| alert.signature           | string       | no       | signature      |        |
| alert.category            | string       | no       | category       |        |
| alert.severity            | i32          | no       | severity       |        |
| alert.rule                | string       | yes      | rule           |        |
| alert.xff                 | string       | yes      | xff            |        |
| alert.matched             | object array | yes      | matched        |        |
| payload                   | string       | yes      | payload        | Base64 |
| app_proto                 | string       | yes      | app_proto      |        |
| http.http_method          | string       | yes      | http_method    |        |
| http.url                  | string       | yes      | http_url       |        |
| http.protocol             | string       | yes      | http_protocol  |        |
| http.status               | u16          | yes      | http_status    |        |
| http.http_request_header  | string       | yes      | http_req_hdr   | Base64 |
| http.http_response_header | string       | yes      | http_resp_hdr  | Base64 |
| http.http_request_body    | string       | yes      | http_req_body  | Base64 |
| http.http_response_body   | string       | yes      | http_resp_body | Base64 |
| http.http_response_line   | string       | yes      | http_resp_line |        |
| flow.pkts_toserver        | u64          | yes      | ts_pkts        |        |
| flow.pkts_toclient        | u64          | yes      | tc_pkts        |        |
| flow.bytes_toserver       | u64          | yes      | ts_bytes       |        |
| flow.bytes_toclient       | u64          | yes      | tc_bytes       |        |

## Matched

object scheam for `alert.matched`

| EveField   | Type         | Optional | DBField    | Desc   |
| ---------- | ------------ | -------- | ---------- | ------ |
| buffer     | string       | yes      | buffer     |        |
| transforms | string array | yes      | transforms |        |
| offset     | u64          | no       | offset     |        |
| length     | u32          | no       | length     |        |
| data       | string       | no       | data       | Base64 |

## Example

```json
{
  "timestamp": "2026-12-16T13:59:45.849825+0800",
  "flow_id": 552214475072004,
  "in_iface": "enp89s0",
  "event_type": "alert",
  "src_ip": "127.0.0.1",
  "src_port": 38658,
  "dest_ip": "127.0.0.1",
  "dest_port": 5002,
  "proto": "TCP",
  "ip_v": 4,
  "pkt_src": "wire/pcap",
  "ether": {
    "ether_type": 2048,
    "src_mac": "00:00:00:00:00:00",
    "dest_mac": "00:00:00:00:00:00"
  },
  "tx_id": 0,
  "alert": {
    "action": "allowed",
    "gid": 1,
    "signature_id": 1000003,
    "rev": 1,
    "signature": "Suspicious base64 and url encoded data in HTTP request body",
    "category": "Web Application Attack",
    "severity": 1,
    "matched": [
      {
        "buffer": "http_client_body",
        "transforms": ["from_base64", "url_decode"],
        "offset": 0,
        "length": 8,
        "data": "Y2F0IC9vcHQ="
      }
    ],
    "rule": "alert http any any -> any any (msg:\"Suspicious base64 and url encoded data in HTTP request body\"; http.request_body; from_base64; url_decode; content:\"cat /opt\"; classtype:web-application-attack; sid:1000003; rev:1;)"
  },
  "ts_progress": "request_complete",
  "tc_progress": "response_complete",
  "http": {
    "hostname": "127.0.0.1",
    "http_port": 5002,
    "url": "/dga",
    "http_user_agent": "PostmanRuntime/7.44.1",
    "http_content_type": "application/json",
    "http_method": "POST",
    "protocol": "HTTP/1.1",
    "status": 400,
    "length": 76,
    "http_request_header": "Q29udGVudC1UeXBlOiB0ZXh0L3BsYWluDQpVc2VyLUFnZW50OiBQb3N0bWFuUnVudGltZS83LjQ0LjENCkFjY2VwdDogKi8qDQpQb3N0bWFuLVRva2VuOiBjNTc0Yzg5NC1kZmVmLTRiZmQtODAwNi00ZjczMGQ0NzNkODkNCkhvc3Q6IDEyNy4wLjAuMTo1MDAyDQpBY2NlcHQtRW5jb2Rpbmc6IGd6aXAsIGRlZmxhdGUsIGJyDQpDb25uZWN0aW9uOiBrZWVwLWFsaXZlDQpDb250ZW50LUxlbmd0aDogNDQNCg0K",
    "http_response_header": "ZGF0ZTogTW9uLCAxNCBKdWwgMjAyNSAwMzo1Njo1OCBHTVQNCnNlcnZlcjogdXZpY29ybg0KY29udGVudC1sZW5ndGg6IDc2DQpjb250ZW50LXR5cGU6IGFwcGxpY2F0aW9uL2pzb24NCg0K",
    "http_response_line": "HTTP/1.1 400 Bad Request\r\n",
    "http_request_body": "WTJGMEpUSXdMMjl3ZEM4bFJUVWxPVEFsT0VRbFJUVWxPRVFsT1RVdWRIaDA=",
    "http_response_body": "eyJkZXRhaWwiOnsic3RhdHVzIjoiRXJyb3IiLCJtZXNzYWdlIjoiSW52YWxpZCBKU09OIERhdGEiLCJlcnJvcl9jb2RlIjo0MDB9fQ=="
  },
  "app_proto": "http",
  "direction": "to_server",
  "flow": {
    "pkts_toserver": 4,
    "pkts_toclient": 3,
    "bytes_toserver": 567,
    "bytes_toclient": 416,
    "start": "2026-12-16T13:59:45.849468+0800",
    "src_ip": "127.0.0.1",
    "dest_ip": "127.0.0.1",
    "src_port": 38658,
    "dest_port": 5002
  },
  "payload": "UE9TVCAvZGdhIEhUVFAvMS4xDQpDb250ZW50LVR5cGU6IHRleHQvcGxhaW4NClVzZXItQWdlbnQ6IFBvc3RtYW5SdW50aW1lLzcuNDQuMQ0KQWNjZXB0OiAqLyoNClBvc3RtYW4tVG9rZW46IGM1NzRjODk0LWRmZWYtNGJmZC04MDA2LTRmNzMwZDQ3M2Q4OQ0KSG9zdDogMTI3LjAuMC4xOjUwMDINCkFjY2VwdC1FbmNvZGluZzogZ3ppcCwgZGVmbGF0ZSwgYnINCkNvbm5lY3Rpb246IGtlZXAtYWxpdmUNCkNvbnRlbnQtTGVuZ3RoOiA0NA0KDQpZMkYwSlRJd0wyOXdkQzhsUlRVbE9UQWxPRVFsUlRVbE9FUWxPVFV1ZEhoMA==",
  "payload_length": 295,
  "stream": 1,
  "host": "suricata"
}
```
