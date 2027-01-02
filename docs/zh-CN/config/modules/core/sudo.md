# Sudo

The `sudo` module displays if sudo credentials are currently cached.
The module will only be shown if credentials are cached.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                 | 默认值                      | 描述                                                                          |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | The format of the module                                                    |
| `符号`               | `'🧙 '`                  | The symbol displayed when credentials are cached                            |
| `style`            | `'bold blue'`            | 此组件的样式。                                                                     |
| `allow_windows`    | `false`                  | Since windows has no default sudo, default is disabled.                     |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### 变量

| 字段      | 示例 | 描述                                   |
| ------- | -- | ------------------------------------ |
| symbol  |    | Mirrors the value of option `symbol` |
| style\* |    | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[sudo]
style = 'bold green'
symbol = '👩‍💻 '
disabled = false
```

```toml
# On windows
# $HOME\.config\starship\config.toml

[sudo]
allow_windows = true
disabled = false
```
