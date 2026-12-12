# cs16-rs 中文版（cn 分支）

基于 maybewewill/cs16-rs（GPL-3.0）的中文适配分支，改动如下：

- **默认中文**：`cl_language` 默认值改为 `schinese`。
  注意：旧版本生成的 `config.cfg`（cs-client.exe 同目录）里保存的
  `cl_language "english"` / `r_refdll "auto"` 会覆盖新默认值。
  升级后请删除旧 `config.cfg`，或把里面两行改成
  `cl_language "schinese"` 与 `r_refdll "dx12"`。
- **默认 DX12**：`r_refdll` 默认值改为 `dx12`（部分 Intel 核显 Vulkan
  设备创建会闪退，DX12 更稳；需要时控制台可改回 `r_refdll "auto"`）。
- **内嵌中文字体**：构建时下载思源黑体 Noto Sans CJK SC（SIL OFL 1.1）
  并嵌入二进制，主菜单 / H 键菜单 / HUD 中文不再显示方框，
  无需再往游戏目录的 `cstrike/resource` 里放字体文件。
- **服务器浏览器**：`master_server` cvar 已接通，默认值
  `ms.cs16.net:27010`（社区主服务器），支持主机名解析；
  控制台 `master_server "地址:端口"` 可换。
- **视角模型晃动**：`cl_bob` 默认 0、`cl_rollangle` 默认 0。
- **协议自适应框架（实验）**：连接先按协议 48 握手，若服务器以
  协议/版本不匹配类理由拒绝，自动按协议 49 重试一次，控制台会打印
  `[cn] protocol 48 rejected (...); retrying once with protocol 49`
  及最终结果。注意这只是改握手时报的协议号，协议 49 生态的模拟器
  票据/HWID 认证并未实现，49 服仍可能拒绝；实测时请把控制台
  `[cn]` 开头的行和拒绝原因回报。

游戏资源仍需挂载自己的 Half-Life / Counter-Strike 1.6 目录
（`--gamedir` 或启动后在设置界面选择），本分支不包含 Valve 资源。
协议仍以 48 为主，不能保证进入协议 49 服务器。
- **性能修复**：内嵌字体改为共享引用（Arc），修复开帧率显示/HUD
  文字时每帧整份复制 16MB 字体导致掉到个位数帧率的问题；
  `tall_scale` 加缓存、服务器浏览器每帧同步不再重复分配。
  帧率上限默认 `fps_max 100` + `fps_override 0`；想测上限可在控制台
  `fps_override 1` 后 `fps_max 0`（不封顶）。`gl_vsync` 默认 0、
  `r_fsr` 默认 0、`gl_msaa` 默认 1，均为性能优先默认。
