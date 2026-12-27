# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### 選項

| 選項                  | 預設                                                                                   | 說明                                                                        |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                                                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🦕 '`                                                                              | 用來表示 Deno 符號的格式化字串                                                        |
| `detect_extensions` | `[]`                                                                                 | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'green bold'`                                                                       | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                               |

### 變數

| 變數      | 範例       | 說明                    |
| ------- | -------- | --------------------- |
| version | `v1.8.3` | The version of `deno` |
| symbol  |          | 對應 `symbol` 選項的設定值    |
| style\* |          | 對應 `style` 選項的設定值     |

### 範例

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
