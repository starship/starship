# Node.js

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `package.json` 文件
- 当前目录包含 `.node-version` 文件
- 当前目录包含 `.nvmrc` 文件
- 当前目录包含 `node_modules` 目录
- 当前目录包含扩展名为 `.js`、`.mjs` 或 `.cjs` 的文件
- 当前目录包含扩展名为 `.ts`、`.mts` 或 `.cts` 的文件

此外，在默认情况下，如果目录中包含了 `bunfig.toml`、`bun.lock` 或 `bun.lockb` 文件，此组件将被隐藏，覆盖以上条件。

### 配置项

| 选项                  | 默认值                                                                                                                                 | 描述                                                                                                    |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | 组件格式化模板。                                                                                              |
| `version_format`    | `'v${raw}'`                                                                                                                         | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`                                            |
| `符号`                | `' '`                                                                                                                              | A format string representing the symbol of Node.js.                                                   |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | 触发此组件的扩展名                                                                                             |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | 触发此组件的文件名                                                                                             |
| `detect_folders`    | `['node_modules']`                                                                                                                  | 触发此组件的文件夹                                                                                             |
| `style`             | `'bold green'`                                                                                                                      | 此组件的样式。                                                                                               |
| `disabled`          | `false`                                                                                                                             | 禁用 `nodejs` 组件。                                                                                       |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### 变量

| 字段              | 示例         | 描述                                                                                                                                                        |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | Mirrors the value of option `symbol`                                                                                                                      |
| style\*         |            | Mirrors the value of option `style`                                                                                                                       |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
