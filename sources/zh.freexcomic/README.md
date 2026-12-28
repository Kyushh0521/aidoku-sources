# zh.freexcomic（漫小肆韓漫）

改编自 Aidoku-Community/sources（https://github.com/Aidoku-Community/sources）的
`sources/zh.freexcomic`，双许可证 MIT / Apache-2.0，见同目录 `LICENSE-MIT`、`LICENSE-APACHE`。

本地改动：
- 默认域名改为 https://www.jjmhw14.com（www.freexcomic.com 只是地址发布页）。
- 新增「自定义网址」设置项（key `customUrl`，见 `res/settings.json`）：留空用默认域名，
  填了用填的，自动补 `https://` 并去掉末尾斜杠；备用站列表写在设置项说明里。
- `res/source.json` 的 urls 更新为当前备用站列表，关闭内置域名选择
  （`allowsBaseUrlSelect: false`），版本 1 → 2。
