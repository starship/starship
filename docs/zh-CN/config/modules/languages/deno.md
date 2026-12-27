# Deno

The `nim` module shows the currently installed version of [Nim](https://nim-lang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### 配置项

| 选项                  | 默认值                                                                                  | 描述                                                         |
| ------------------- | ------------------------------------------------------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                                                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🦕 '`                                                                              | 用于表示 Deno 的格式化字符串                                          |
| `detect_extensions` | `[]`                                                                                 | 触发此组件的扩展名                                                  |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                                                                 | 触发此组件的文件夹                                                  |
| `style`             | `'green bold'`                                                                       | 此组件的样式。                                                    |
| `disabled`          | `false`                                                                              | 禁用 `deno` 组件                                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v1.8.3` | `deno` 版本                            |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
