# rust-monorepo

基于 [Cargo Workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html) 的 Rust monorepo 项目。

## 项目结构

```
.
├── Cargo.toml              # workspace 根配置
├── rust-toolchain.toml     # 工具链版本（stable）
├── crates/
│   ├── core/               # 共享库
│   └── cli/                # 命令行应用（依赖 core）
└── target/                 # 构建产物（已 gitignore）
```

## 环境要求

- [Rust](https://www.rust-lang.org/tools/install)（stable，项目根目录 `rust-toolchain.toml` 会自动选用）

```bash
rustc --version
cargo --version
```

## 快速开始

```bash
# 构建全部 crate
cargo build

# 运行测试
cargo test

# 运行 CLI（默认问候 "world"）
cargo run -p cli

# 传入参数
cargo run -p cli -- Alice
```

## 常用命令

| 命令 | 说明 |
|------|------|
| `cargo build` | 构建 workspace 内所有 crate |
| `cargo build -p core` | 仅构建指定 crate |
| `cargo test` | 运行全部测试 |
| `cargo test -p core` | 仅运行指定 crate 的测试 |
| `cargo run -p cli` | 运行 CLI 二进制 |
| `cargo check` | 快速类型检查（不产出二进制） |
| `cargo build --release` | Release 构建（已启用 LTO） |

## 添加新 crate

在 `crates/` 下创建新 crate 后，会自动被 workspace 的 `members = ["crates/*"]` 纳入。

```bash
# 新建库 crate
cargo new crates/my-lib --lib

# 新建二进制 crate
cargo new crates/my-app --bin
```

在子 crate 的 `Cargo.toml` 中继承 workspace 元数据：

```toml
[package]
name = "my-lib"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
```

若需依赖 workspace 内其他 crate，在根 `Cargo.toml` 的 `[workspace.dependencies]` 中声明路径依赖，子 crate 中引用：

```toml
# 根 Cargo.toml
[workspace.dependencies]
core = { path = "crates/core" }

# 子 crate Cargo.toml
[dependencies]
core.workspace = true
```

## Crate 说明

| Crate | 类型 | 说明 |
|-------|------|------|
| `core` | library | 共享业务逻辑与工具函数 |
| `cli` | binary | 命令行入口，调用 `core` |

## License

MIT OR Apache-2.0
