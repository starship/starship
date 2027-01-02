# CPP

The `cpp` module shows some information about your `C++` compiler. When enabled,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                  | 默认值                                                                              | 描述                                                         |
| ------------------- | -------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | The format string for the module.                          |
| `version_format`    | `'v${raw}'`                                                                      | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'C++ '`                                                                         | The symbol used before displaying the compiler details     |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                                                             | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                                                             | 触发此组件的文件夹                                                  |
| `commands`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | How to detect what the compiler is                         |
| `style`             | `'bold 149'`                                                                     | 此组件的样式。                                                    |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                 |

### 变量

| 字段      | 示例      | 描述                                   |
| ------- | ------- | ------------------------------------ |
| name    | clang++ | 编译器的名称                               |
| version | 13.0.0  | 编译器的版本                               |
| symbol  |         | Mirrors the value of option `symbol` |
| style   |         | Mirrors the value of option `style`  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 示例

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```
