# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### 配置项

| 选项                  | 默认值                                                                                                      | 描述                                                         |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | The format string for the module.                          |
| `version_format`    | `'v${raw}'`                                                                                              | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🐪 '`                                                                                                  | The symbol used before displaying the version of Perl      |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | 触发此组件的扩展名                                                  |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                                                                                     | 触发此组件的文件夹                                                  |
| `style`             | `'bold 149'`                                                                                             | 此组件的样式。                                                    |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `v5.26.1` | The version of `perl`                |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
