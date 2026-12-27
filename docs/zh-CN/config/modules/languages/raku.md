# Raku

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### 配置项

| 选项                  | 默认值                                              | 描述                                                         |
| ------------------- | ------------------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | The format string for the module.                          |
| `version_format`    | `'${raw}'`                                       | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🦋 '`                                          | The symbol used before displaying the version of Raku      |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | 触发此组件的扩展名                                                  |
| `detect_files`      | `['META6.json']`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                             | 触发此组件的文件夹                                                  |
| `style`             | `'bold 149'`                                     | 此组件的样式。                                                    |
| `disabled`          | `false`                                          | Disables the `raku` module.                                |

### 变量

| 字段         | 示例     | 描述                                   |
| ---------- | ------ | ------------------------------------ |
| version    | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol     |        | Mirrors the value of option `symbol` |
| style\*    |        | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
