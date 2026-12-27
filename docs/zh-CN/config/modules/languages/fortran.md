# Fortran

The `fortran` module shows the current compiler version of Fortran.

### 配置项

| 选项                  | 默认值                                                                                                                         | 描述                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `符号`                | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.  |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | 组件格式化模板。                                                   |
| `version_format`    | `'${raw}'`                                                                                                                  | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | 此组件的样式。                                                    |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | 触发此组件的扩展名                                                  |
| `detect_files`      | `['fpm.toml']`                                                                                                              | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                                                                                                        | 触发此组件的文件夹                                                  |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | How to detect what the compiler is                         |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                             |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| name    | gfortran | 编译器的名称                               |
| version | `14.2.0` | The version of the Fortran compiler  |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
