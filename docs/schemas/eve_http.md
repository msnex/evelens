# HTTP Schema

include [Eve Header](./eve_header.md)

| EveField                  | Type   | Optional | DBField      | Desc   |
| ------------------------- | ------ | -------- | ------------ | ------ |
| http.http_method          | string | yes      | method       |        |
| http.hostname             | string | yes      | hostname     |        |
| http.url                  | string | yes      | url          |        |
| http.http_user_agent      | string | yes      | user_agent   |        |
| http.protocol             | string | yes      | protocol     |        |
| http.status               | u16    | yes      | status       |        |
| http.http_content_type    | string | yes      | content_type |        |
| http.xff                  | string | yes      | xff          |        |
| http.http_request_header  | string | yes      | req_hdr      |        |
| http.http_response_header | string | yes      | resp_hdr     |        |
| http.http_request_body    | string | yes      | req_body     | Base64 |
| http.http_response_body   | string | yes      | resp_body    | Base64 |
| http.http_response_line   | string | yes      | resp_line    |        |

## Example

```json
{
  "timestamp": "2026-12-17T10:26:17.210479+0800",
  "flow_id": 283067690366137,
  "in_iface": "ens3",
  "event_type": "http",
  "src_ip": "210.47.244.250",
  "src_port": 54032,
  "dest_ip": "10.0.0.21",
  "dest_port": 9081,
  "proto": "TCP",
  "ip_v": 4,
  "pkt_src": "wire/pcap",
  "ether": {
    "ether_type": 2048,
    "src_mac": "14:14:4b:6b:0c:85",
    "dest_mac": "14:14:4b:7d:4f:dd"
  },
  "flow": {
    "pkts_toserver": 9,
    "pkts_toclient": 5,
    "bytes_toserver": 2534,
    "bytes_toclient": 3640,
    "start": "2026-12-17T15:05:48.225536+0800"
  },
  "tx_id": 0,
  "http": {
    "hostname": "210.47.244.250",
    "url": "/PSIA/Custom/SelfExt/userCheck",
    "http_user_agent": "Mozilla/5.0 (Windows; U; Windows NT 6.1; zh-CN; rv:1.9.2.4) Gecko/20100611 Firefox/3.6.4",
    "xff": "10.0.0.71",
    "http_content_type": "text/html",
    "http_method": "GET",
    "protocol": "HTTP/1.0",
    "status": 404,
    "length": 9774,
    "http_request_header": "Host: 210.47.244.250\r\nX-Real-IP: 10.0.0.71\r\nX-Forwarded-For: 10.0.0.71\r\nConnection: close\r\nAccept-Language: zh-cn,en-us;q=0.7,en;q=0.3\r\nAccept-Encoding: gzip,deflate\r\nAccept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8\r\nUser-Agent: Mozilla/5.0 (Windows; U; Windows NT 6.1; zh-CN; rv:1.9.2.4) Gecko/20100611 Firefox/3.6.4\r\nAccept-Charset: GBK,utf-8;q=0.7,*;q=0.3\r\nAuthorization: Basic YWRtaW46YWJj\r\n\r\n",
    "http_response_header": "Content-Type: text/html;charset=UTF-8\r\n$WSEP: \r\nContent-Language: zh-CN\r\nContent-Length: 9774\r\nSet-Cookie: JSESSIONID=0000311-6a5nkcN6TGgL49rdtdn:19ougjr8r; Path=/\r\nDate: Fri, 31 May 2019 10:28:26 GMT\r\nServer: WebSphere Application Server/6.1\r\nExpires: Thu, 01 Dec 1994 16:00:00 GMT\r\nCache-Control: no-cache=\"set-cookie, set-cookie2\"\r\n\r\n",
    "http_response_line": "HTTP/1.0 404 Not Found\r\n",
    "http_response_body": "5a+55LiN6LW377yM5L2g6K6/6Zeu55qE6aG16Z2i5LiN5a2Y5Zyo77yB"
  },
  "xff": "10.0.0.71",
  "host": "GTi"
}
```
