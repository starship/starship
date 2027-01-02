# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                  | 默认值                                    | 描述                                                      |
| ------------------- | -------------------------------------- | ------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | 组件格式化模板。                                                |
| `符号`                | `'direnv '`                            | The symbol used before displaying the direnv context.   |
| `style`             | `'bold bright-yellow'`                 | 此组件的样式。                                                 |
| `disabled`          | `true`                                 | Disables the `direnv` module.                           |
| `detect_extensions` | `[]`                                   | 触发此组件的扩展名                                               |
| `detect_files`      | `['.envrc']`                           | 触发此组件的文件名                                               |
| `detect_folders`    | `[]`                                   | 触发此组件的文件夹                                               |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Which environment variables should trigger this module. |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.       |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not allowed.   |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.        |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.        |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.    |

### 变量

| 字段      | 示例                  | 描述                                      |
| ------- | ------------------- | --------------------------------------- |
| loaded  | `loaded`            | Whether the current rc file is loaded.  |
| allowed | `denied`            | Whether the current rc file is allowed. |
| rc_path | `/home/test/.envrc` | The current rc file path.               |
| symbol  |                     | `symbol`对应值.                            |
| style\* | `red bold`          | Mirrors the value of option `style`.    |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
