# R

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/). 此组件将在符合以下任意条件时显示：

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'📐 '`                              | A format string representing the symbol of R.              |
| `style`             | `'blue bold'`                        | 此组件的样式。                                                    |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Which extensions should trigger this module                |
| `detect_files`      | `['DESCRIPTION']`                    | Which filenames should trigger this module                 |
| `detect_folders`    | `['.Rproj.user']`                    | Which folders should trigger this module                   |
| `disabled`          | `false`                              | Disables the `rlang` module.                               |

### 变量

| 字段      | 示例            | 描述                                   |
| ------- | ------------- | ------------------------------------ |
| version | `v4.0.5`      | The version of `R`                   |
| symbol  |               | Mirrors the value of option `symbol` |
| style   | `'blue bold'` | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
