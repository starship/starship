# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### 配置项

| 选项                  | 默认值                                             | 描述                                                    |
| ------------------- | ----------------------------------------------- | ----------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                      |
| `version_format`    | `'v${raw}'`                                     | 版本格式                                                  |
| `符号`                | `'🐃 '`                                         | The symbol used before displaying the version of Buf. |
| `detect_extensions` | `[]`                                            | 触发此组件的扩展名                                             |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | 触发此组件的文件名                                             |
| `detect_folders`    | `[]`                                            | 触发此组件的文件夹                                             |
| `style`             | `'bold blue'`                                   | 此组件的样式。                                               |
| `disabled`          | `false`                                         | Disables the `elixir` module.                         |

### 变量

| 字段        | 示例       | 描述                                   |
| --------- | -------- | ------------------------------------ |
| `version` | `v1.0.0` | The version of `buf`                 |
| `符号`      |          | Mirrors the value of option `symbol` |
| `style`\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
