# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `stack.yaml` 文件
- 当前目录包含 `cabal.project` 文件
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### 配置项

| 选项                  | 默认值                                  | 描述                                                 |
| ------------------- | ------------------------------------ | -------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                           |
| `符号`                | `'λ '`                               | A format string representing the symbol of Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | 触发此组件的扩展名                                          |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | 触发此组件的文件名                                          |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                          |
| `style`             | `'bold purple'`                      | 此组件的样式。                                            |
| `disabled`          | `false`                              | 禁用 `haskell` 组件。                                   |

### 变量

| 字段           | 示例          | 描述                                                                                      |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| symbol       |             | Mirrors the value of option `symbol`                                                    |
| style\*      |             | Mirrors the value of option `style`                                                     |

\*: 此变量只能作为样式字符串的一部分使用
