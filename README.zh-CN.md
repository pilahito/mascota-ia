# MascotaIA

用 **Rust** 编写的 **Linux/TitanOS**（Wayland/Hyprland）桌面宠物，
显示你的 AI 智能体正在做什么：工作中、等你回复、出错、休息或
已完成，带消息气泡、本地提醒和诚实的令牌计数。受
[McPet](https://github.com/songconmaisaix31-design/mcpet) 的想法
启发独立实现；未复制其代码或美术（该项目无项目许可证）。

- **Kawaii贴纸按钮（0.9.0）**：径向菜单、气泡、面板与设置使用
  **20 个原创动漫贴纸插画**，带粗白描边、柔和阴影、水晶高光、
  漂浮投影、胶囊标签与弹性弹跳，并与 5 种主题协调。在设置中关闭
  后恢复普通按钮。es/en/zh-CN。
- **16 只 Q 版精灵宠物**，每种状态一帧，每只 **6 种面部表情**，
  另有 6 只矢量宠物。大小可调。
- **情绪与活力（0.5.0）**：10 种情绪（开心、心动、自豪、好奇、
  专注、惊讶、困倦、生气、亲昵、庆祝），带漂浮符号（♥ ★ ? ⚙ Z）、
  短语、眨眼与呼吸。点击更换情绪，长按是亲昵模式 ♥，拖动会让她
  惊讶。可选轻柔声音，**默认关闭**。一切都可在面板中关闭。
- **连接面板（0.5.0）**：agy（Google Antigravity）、
  Google/Gemini CLI、Claude、Codex 与 OpenCode/其他 MCP，状态诚实，
  无信号时显示「无数据」。请在**每个智能体内**登录；MascotaIA
  从不索要密码或读取令牌。
- **关于 Google 的真相**：在 agy 中用 Google 登录使用你的账号/
  套餐配额；这**不会**给你 API 密钥。Gemini API 密钥需另行在
  **Google AI Studio**（https://aistudio.google.com/apikey）创建，
  可选地仅保存在你的电脑
  `~/.config/mascota-ia/gemini-api-key.env`（权限 600，绝不显示）。
  个人账号的免费与 AI Pro/Ultra Gemini CLI 登录已于
  **2026-06-18** 迁移到 agy；Gemini CLI 继续支持 API 密钥、
  Vertex AI 或 Code Assist 许可。详见
  [docs/CONEXIONES-GOOGLE.md](docs/CONEXIONES-GOOGLE.md)。
- **应用内更新**：检查 `pilahito/mcpet` 发布，有新版本时提醒，
  仅在明确确认后下载；验证大小与 SHA-256（如有公布），单独解压，
  绝不删除设置或宠物。绝不静默更新。
- **小游戏**：迷你俄罗斯方块与像素乒乓，宠物会反应并参与
  （快捷键 T/P、方向键、空格），本地成就保存。
- **优化想法**：性能模式（休息时 600 ms 重绘，平时 120 ms）、
  沿底边散步并坐在角落、可选多只宠物、季节服装、本地时钟、
  25 分钟番茄钟与键盘快捷键。全部可关闭。
- **实时本地天气与时间（0.10.0）**：首次开启时，宠物会在气泡中请你「填写你的城市或邮政编码」；填写后从列表中选择你的城市确认（Open-Meteo免费地理编码，无需密钥），仅保存在你的电脑上，可更改可删除，绝不追踪。位置由你填写，免费
  Open-Meteo、无需密钥，可关闭。下雨打伞 ☂ 并落雨滴，晴天戴墨镜
  🕶，下雪戴围巾 🧣 并飘雪花，夜晚有月亮 🌙，早晨打哈欠，
  炎热扇扇子，大风头发乱；还有生日 🎂、倒计时、电量低 🪫、
  CPU 过热 💦 与音乐播放时跳舞 🎵。
- **自有 stdio MCP 服务器**（`mascota-ia mcp`），智能体可汇报
  状态、令牌与提醒。指南：
  [docs/CONECTAR-AGENTES.md](docs/CONECTAR-AGENTES.md)。
- **语言**：西班牙语（es-ES）、English 与中文（zh-CN）覆盖整个
  界面；默认检测系统语言，选择会保存。
- 无强制账号或云端。数据只留在你的电脑。

```bash
cargo build --release
cp target/release/mascota-ia ~/.local/bin/
mascota-ia                 # 桌面宠物
mascota-ia conexiones      # 诚实的连接检测
mascota-ia doctor
claude mcp add mascota-ia -- mascota-ia mcp
agy mcp add mascota-ia mascota-ia mcp
```

透明悬浮窗口在 TitanOS/Hyprland 上尚未验证，需在电脑上测试。
MIT 许可证；致谢见 [CREDITOS.md](CREDITOS.md)。

## 0.7.0：高级菜单与精致界面

右键宠物打开径向菜单（说话、游戏、情绪、宠物、连接、天气、设置、面板；
含子菜单、可见的 1–8 快捷键、平滑打开与自动关闭），按分区的主菜单带
搜索（Ctrl+K），气泡快捷操作，5 种统一主题，M/H/G/C/A/W/E 与 Esc
快捷键，可选 `yad` 托盘菜单（无 yad 时显示“无数据”）。支持
es/en/zh-CN，全部可关闭；宠物仍然自由活动、没有标签页。

## 0.6.0：在屏幕上自由活动，没有标签页

启动时**只有宠物**透明地漂浮在桌面上，带着小气泡——没有标签页，
没有可见面板。休息时她沿屏幕底部从一个角走到另一个角。设置/
连接/游戏面板只在**右键或气泡上的 ▢ 按钮**时出现；窗口会变大
显示面板，关闭后缩回只剩宠物。可选**点击穿透**（面板、F8 或
右键），让她不挡点击；在 Hyprland 中绑定 `mascota-ia interactuar`
（例如 `SUPER+F8`）即可再次触摸她。Wayland 位置与点击穿透在
Hyprland 上**尚未验证**，需在 TitanOS 上测试。
