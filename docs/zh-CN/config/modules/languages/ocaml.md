# OCaml

The `php` module shows the currently installed version of [PHP](https://www.php.net/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### 配置项

| 选项                        | 默认值                                                                      | 描述                                                         |
| ------------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------------- |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | The format string for the module.                          |
| `version_format`          | `'v${raw}'`                                                              | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                      | `'🐫 '`                                                                  | The symbol used before displaying the version of OCaml.    |
| `global_switch_indicator` | `''`                                                                     | The format string used to represent global OPAM switch.    |
| `local_switch_indicator`  | `'*'`                                                                    | The format string used to represent local OPAM switch.     |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | 触发此组件的扩展名                                                  |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | 触发此组件的文件名                                                  |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | 触发此组件的文件夹                                                  |
| `style`                   | `'bold yellow'`                                                          | 此组件的样式。                                                    |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                               |

### 变量

| 字段               | 示例           | 描述                                                                                       |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | The active OPAM switch                                                                   |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbol           |              | Mirrors the value of option `symbol`                                                     |
| style\*          |              | Mirrors the value of option `style`                                                      |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
