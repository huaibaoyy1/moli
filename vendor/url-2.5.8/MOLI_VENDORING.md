# url 2.5.8

本目录是 crates.io `url` 2.5.8 正式版源码（去掉了测试目录），许可证见 `LICENSE-MIT`、`LICENSE-APACHE`。

本地改动有两处。

一处在 `src/parser.rs` 的 `PATH`：路径里的 `^`、`|` 编码成 `%5E`、`%7C`，与 Chrome 156 一致（上游原样保留）。

另一处在 `src/host.rs` 的 `Host::parse_cow`：主机名中的空格不再判为非法，而是编码成 `%20`；
星号编码成 `%2A`（上游原样保留）。
Chrome 154 对 `new URL()`、`fetch()`、`Request`、`WebSocket`、`EventSource`、`a.href` 等都这样处理，
WHATWG 标准和上游库则把空格列为禁用字符。其余禁用字符的行为与上游一致。

升级时先看上游是否已提供自定义禁用字符表的入口，有则改用入口并删除本目录。
