# Bun

The `cobol` module shows the currently installed version of COBOL.
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `bun.lock` 文件
- 当前目录包含一个 `bun.lockb` 文件
- 当前目录包含 `bunfig.toml` 文件

### 配置项

| 选项                  | 默认值                                        | 描述                                                         |
| ------------------- | ------------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🥟 '`                                    | 用于表示 Bun 的格式化字符串                                           |
| `detect_extensions` | `[]`                                       | 触发此组件的扩展名                                                  |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                       | 触发此组件的文件夹                                                  |
| `style`             | `'bold red'`                               | 此组件的样式。                                                    |
| `disabled`          | `false`                                    | 禁用`bun`组件                                                  |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v0.1.4` | `bun` 版本                             |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

#### 自定义格式

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
