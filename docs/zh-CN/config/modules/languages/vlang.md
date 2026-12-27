# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### 配置项

| 选项                  | 默认值                                          | 描述                                                         |
| ------------------- | -------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                  | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'V '`                                       | A format string representing the symbol of V               |
| `detect_extensions` | `['v']`                                      | 触发此组件的扩展名                                                  |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                         | 触发此组件的文件夹                                                  |
| `style`             | `'blue bold'`                                | 此组件的样式。                                                    |
| `disabled`          | `false`                                      | Disables the `vlang` module.                               |

### 变量

| 字段      | 示例     | 描述                                   |
| ------- | ------ | ------------------------------------ |
| version | `v0.2` | The version of `v`                   |
| symbol  |        | Mirrors the value of option `symbol` |
| style\* |        | Mirrors the value of option `style`  |

### 示例

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
