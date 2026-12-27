# Solidity

较多转义，无视换行

- The current directory contains a file with the `.sol` extension

### 配置项

| 选项                  | 默认值                                 | 描述                                                         |
| ------------------- | ----------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'S '`                              | A format string representing the symbol of Solidity        |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                         |
| `detect_extensions` | `['sol']`                           | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                | 触发此组件的文件夹                                                  |
| `style`             | `'bold blue'`                       | 此组件的样式。                                                    |
| `disabled`          | `false`                             | Disables this module.                                      |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v0.8.1` | The version of `solidity`            |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
