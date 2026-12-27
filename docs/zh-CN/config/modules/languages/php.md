# PHP

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `composer.json` 文件
- The current directory contains a `.php-version` file
- The current directory contains a `.php` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🐘 '`                              | 这个字段的内容会显示在当前 PHP 版本之前。                                    |
| `detect_extensions` | `['php']`                            | 触发此组件的扩展名                                                  |
| `detect_files`      | `['composer.json', '.php-version']`  | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'147 bold'`                         | 此组件的样式。                                                    |
| `disabled`          | `false`                              | 禁用 `php` 组件。                                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v7.3.8` | The version of `php`                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[php]
format = 'via [🔹 $version](147 bold) '
```
