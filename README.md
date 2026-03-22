# vrctts

这是一个 `React + TypeScript + Vite + Tauri` 的桌面应用模板，目标是提供一个面向实时语音合成（TTS）的 VRChat 工具环境。

## 项目简介

- 名称：`vrctts`
- 平台：跨平台桌面（Windows/Mac/Linux，主要测试 Windows）
- 栈：React + TypeScript + Vite（前端） + Tauri（后端 & 本地系统集成）
- 主要功能：本地/在线 TTS、VoiceLoop、OSC 传输、音频输出控制、快捷键/插件扩展

## 目录结构

- `src/`：前端项目源代码
- `src-tauri/`：Tauri 后端 Rust 代码与配置
- `public/`：静态资源
- `package.json`：前端依赖与脚本
- `Cargo.toml`：Tauri/Rust 依赖

## 本地开发

1. 安装依赖

   ```bash
   npm install
   ```

2. 启动前端 + Tauri 开发模式

   ```bash
   npm run tauri dev
   ```

3. 访问应用（Tauri 会打开本地窗口），并自动启用热重载（HMR）。

## 构建发布

- 生产构建：

  ```bash
  npm run tauri build
  ```

- 输出目录：`src-tauri/target/release/bundle`（包含安装包）

## 代码规范

- TypeScript + React 代码
- ESLint：推荐开启类型检查规则
- Prettier：可选（项目中未强制）

### 推荐 ESLint 配置（`eslint.config.js`）

```js
export default defineConfig([
  globalIgnores(['dist']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [
      tseslint.configs.recommendedTypeChecked,
      // tseslint.configs.strictTypeChecked,
      // tseslint.configs.stylisticTypeChecked,
    ],
    languageOptions: {
      parserOptions: {
        project: ['./tsconfig.node.json', './tsconfig.app.json'],
        tsconfigRootDir: import.meta.dirname,
      },
    },
  },
])
```

## 功能说明（参考）

- `src-tauri/src/tts.rs`：TTS 语音合成核心逻辑
- `src-tauri/src/osc.rs`：OSC 协议通信（VRChat/Unity 互联）
- `src-tauri/src/audio.rs`：音频设备管理与输出
- `src-tauri/src/main.rs`：Tauri 命令与插件接口

## 常见问题

- **运行失败：依赖缺失？**
  - 先确保 Rust + cargo 已正确安装（建议使用最新稳定版）。
  - Windows 需安装 `Visual Studio Build Tools` 或相关 C++ 编译器。

- **打包后无法识别麦克风/音频设备？**
  - 检查系统权限与设备驱动，使用管理员权限运行

## 贡献

欢迎通过 PR、Issue 参与：

- 代码优化
- 新 TTS 引擎集成
- OSC/VRChat 特性支持

## 许可

本项目默认 MIT 或 Apache 2.0（请根据实际授权文件补充）。

