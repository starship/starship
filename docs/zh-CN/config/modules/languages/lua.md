# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                                         |
| ------------------- | ------------------------------------ | -------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`                 |
| `符号`                | `'🌙 '`                              | A format string representing the symbol of Lua.                            |
| `detect_extensions` | `['lua']`                            | 触发此组件的扩展名                                                                  |
| `detect_files`      | `['.lua-version']`                   | 触发此组件的文件名                                                                  |
| `detect_folders`    | `['lua']`                            | 触发此组件的文件夹                                                                  |
| `style`             | `'bold blue'`                        | 此组件的样式。                                                                    |
| `lua_binary`        | `'lua'`                              | Configures the lua binary that Starship executes when getting the version. |
| `disabled`          | `false`                              | Disables the `lua` module.                                                 |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v5.4.0` | The version of `lua`                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
