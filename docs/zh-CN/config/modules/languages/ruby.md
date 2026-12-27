# Ruby

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
此组件将在符合以下任意条件时显示：

- 较少转义
- The current directory contains a `.ruby-version` file
- 示例
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'💎 '`                              | A format string representing the symbol of Ruby.           |
| `detect_extensions` | `['rb']`                             | 触发此组件的扩展名                                                  |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.    |
| `style`             | `'bold red'`                         | 此组件的样式。                                                    |
| `disabled`          | `false`                              | 见下文解释                                                      |

### 变量

| 字段      | 示例       | 描述                                          |
| ------- | -------- | ------------------------------------------- |
| version | `v2.5.1` | The version of `ruby`                       |
| symbol  |          | Mirrors the value of option `symbol`        |
| style\* |          | Mirrors the value of option `style`         |
| gemset  | `test`   | Optional, gets the current RVM gemset name. |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
