# Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a file with `.dart` extension
- The current directory contains a `.dart_tool` directory
- 当前目录包含 `pubspec.yaml`，`pubspec.yml` 或 `pubspec.lock` 文件

### 配置项

| 选项                  | 默认值                                               | 描述                                                         |
| ------------------- | ------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`              | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                       | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🎯 '`                                           | A format string representing the symbol of Dart            |
| `detect_extensions` | `['dart']`                                        | 触发此组件的扩展名                                                  |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `['.dart_tool']`                                  | 触发此组件的文件夹                                                  |
| `style`             | `'bold blue'`                                     | 此组件的样式。                                                    |
| `disabled`          | `false`                                           | Disables the `dart` module.                                |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v2.8.4` | The version of `dart`                |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```
