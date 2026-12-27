# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### 配置项

| 选项                  | 默认值                                            | 描述                                                         |
| ------------------- | ---------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                    | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | 触发此组件的扩展名                                                  |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | 触发此组件的文件夹                                                  |
| `符号`                | `'⌘ '`                                         | A format string representing the symbol of Haxe.           |
| `style`             | `'bold fg:202'`                                | 此组件的样式。                                                    |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v4.2.5` | The version of `haxe`                |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
