# zh.picacomic（嗶咔漫畫）

改编自 Aidoku-Community/sources（https://github.com/Aidoku-Community/sources）的
`sources/zh.picacomic`，双许可证 MIT / Apache-2.0，见同目录 `LICENSE-MIT`、`LICENSE-APACHE`。

本地改动：
- 修复「无法访问，需检查登录状态」：上游 `gen_time()` 把 `current_date()`
  的 f64 秒数直接 `to_string()`，得到带小数点的时间戳，服务器以
  400 / error 1029 `time is not sync` 拒绝所有请求（含登录）。
  改为取整为整数秒 `(current_date() as u64).to_string()`。
  2026-12-28 服务器实测：小数时间戳登录接口 400/1029，整数时间戳
  400/1004（账号不存在，接口与签名正常），未登录请求列表 401/1005。
- 新增「自定义网址」设置项（key `customUrl`，见 `res/settings.json`）：
  留空用默认 API 域名 https://picaapi.picacomic.com，填了用填的
  （作用到实际 API 请求域名，含登录），自动补 `https://` 并去掉末尾斜杠。
  网页域名 manhuabika.com / manhuapica.com 不是 API 域名，不要填。
- 登录失败错误信息带上 HTTP 状态码。
- `res/source.json` 关闭内置域名选择（`allowsBaseUrlSelect: false`），版本 4 → 5。
