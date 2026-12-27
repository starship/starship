# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
当处于一个 nix-shell 环境中时，此组件会被显示。

### 配置项

| 选项            | 默认值                                          | 描述                                                                    |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | 组件格式化模板。                                                              |
| `符号`          | `'❄️  '`                                     | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                | 此组件的样式。                                                               |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'纯色'`                                       | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | 禁用 `nix_shell` 组件。                                                    |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### 变量

| 字段      | 示例      | 描述                                                                            |
| ------- | ------- | ----------------------------------------------------------------------------- |
| state   | `纯色`    | The state of the nix-shell                                                    |
| name    | `lorri` | The name of the nix-shell                                                     |
| level   | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol  |         | Mirrors the value of option `symbol`                                          |
| style\* |         | Mirrors the value of option `style`                                           |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
