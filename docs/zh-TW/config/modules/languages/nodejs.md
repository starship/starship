# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### 選項

| 選項                  | 預設                                                                                                                                  | 說明                                                                                                    |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | 此模組的格式。                                                                                               |
| `version_format`    | `'v${raw}'`                                                                                                                         | The version format. Available vars are `raw`, `major`, `minor`, & `patch`                             |
| `符號`                | `' '`                                                                                                                              | 用來表示 Node.js 符號的格式化字串。                                                                                |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | 應觸發此模組的副檔名。                                                                                           |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | 應觸發此模組的檔案名稱。                                                                                          |
| `detect_folders`    | `['node_modules']`                                                                                                                  | 應觸發此模組的資料夾名稱。                                                                                         |
| `style`             | `'bold green'`                                                                                                                      | 這個模組的風格。                                                                                              |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                         |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### 變數

| 變數              | 範例         | 說明                                                                                                                                                        |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | 對應 `symbol` 選項的設定值                                                                                                                                        |
| style\*         |            | 對應 `style` 選項的設定值                                                                                                                                         |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
