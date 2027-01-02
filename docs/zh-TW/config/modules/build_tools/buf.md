# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### 選項

| 選項                  | 預設                                              | 說明                                                    |
| ------------------- | ----------------------------------------------- | ----------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                      |
| `version_format`    | `'v${raw}'`                                     | The version format.                                   |
| `符號`                | `'🐃 '`                                         | The symbol used before displaying the version of Buf. |
| `detect_extensions` | `[]`                                            | 應觸發此模組的副檔名。                                           |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | 應觸發此模組的檔案名稱。                                          |
| `detect_folders`    | `[]`                                            | 應觸發此模組的資料夾名稱。                                         |
| `style`             | `'bold blue'`                                   | 這個模組的風格。                                              |
| `disabled`          | `false`                                         | Disables the `buf` module.                            |

### 變數

| 變數        | 範例       | 說明                   |
| --------- | -------- | -------------------- |
| `version` | `v1.0.0` | The version of `buf` |
| `符號`      |          | 對應 `symbol` 選項的設定值   |
| `style`\* |          | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
