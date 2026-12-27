# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
這個模組將在下列其中一個條件滿足時顯示：

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🦀 '`                              | A format string representing the symbol of Rust                           |
| `detect_extensions` | `['rs']`                             | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['Cargo.toml']`                     | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold red'`                         | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `rust` module.                                               |

### 變數

| 變數        | 範例                | 說明                                           |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbol    |                   | 對應 `symbol` 選項的設定值                           |
| style\*   |                   | 對應 `style` 選項的設定值                            |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
