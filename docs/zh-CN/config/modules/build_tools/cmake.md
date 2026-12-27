# CMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). 默认情况下，此组件将在满足以下任意条件时启用：

- 当前目录包含 `CMakeLists.txt` 文件
- 当前目录包含 `CMakeCache.txt` 文件

### 配置项

| 选项                  | 默认值                                    | 描述                                                         |
| ------------------- | -------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                            | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'△ '`                                 | The symbol used before the version of cmake.               |
| `detect_extensions` | `[]`                                   | Which extensions should trigger this module                |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | Which filenames should trigger this module                 |
| `detect_folders`    | `[]`                                   | Which folders should trigger this module                   |
| `style`             | `'bold blue'`                          | 此组件的样式。                                                    |
| `disabled`          | `false`                                | Disables the `cmake` module.                               |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `v3.17.3` | cmake 版本                             |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
