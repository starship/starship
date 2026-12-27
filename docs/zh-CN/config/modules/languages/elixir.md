# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `mix.exs` 文件.

### 配置项

| 选项                  | 默认值                                  | 描述                                                              |
| ------------------- | ------------------------------------ | --------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module elixir.                               |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`      |
| `符号`                | `'💧 '`                              | The symbol used before displaying the version of Elixir/Erlang. |
| `detect_extensions` | `[]`                                 | 触发此组件的扩展名                                                       |
| `detect_files`      | `['mix.exs']`                        | 触发此组件的文件名                                                       |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                       |
| `style`             | `'bold purple'`                      | 此组件的样式。                                                         |
| `disabled`          | `false`                              | Disables the `elixir` module.                                   |

### 变量

| 字段          | 示例      | 描述                                   |
| ----------- | ------- | ------------------------------------ |
| version     | `v1.10` | The version of `elixir`              |
| otp_version |         | The otp version of `elixir`          |
| symbol      |         | Mirrors the value of option `symbol` |
| style\*     |         | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
