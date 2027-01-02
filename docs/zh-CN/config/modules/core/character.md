# 字符

`character` 组件用于在您输入终端的文本旁显示一个字符（通常是一个箭头）。

这个字符可以告诉您上一个命令是否执行成功。有两种方式：

- 更换颜色（`red`/`green`）
- changing shape (`❯`/`✖`)

默认情况下只会更改颜色。 If you also want to change its shape take a
look at [this example](#with-custom-error-shape).

> [!WARNING]
> The legacy `vicmd_symbol` alias has been removed. Use `vimcmd_symbol` instead.

> [!WARNING]
> `vimcmd_symbol` is only supported in cmd, fish, PowerShell, pwsh and zsh.
> `vimcmd_replace_one_symbol`, `vimcmd_replace_symbol`, and `vimcmd_visual_symbol` are only supported in fish due to [upstream issues with mode detection in zsh](https://github.com/starship/starship/issues/625#issuecomment-732454148).

### 配置项

| 选项                          | 默认值                  | 描述                                                                                      |
| --------------------------- | -------------------- | --------------------------------------------------------------------------------------- |
| `format`                    | `'$symbol '`         | 用在输入文本之前的格式字符串。                                                                         |
| `success_symbol`            | `'[❯](bold green)'`  | 当前一条命令执行成功时，用在输入文本之前的格式字符串。                                                             |
| `error_symbol`              | `'[❯](bold red)'`    | 当前一条命令执行失败时，用在输入文本之前的格式字符串。                                                             |
| `vimcmd_symbol`             | `'[❮](bold green)'`  | The format string used before the text input if the shell is in vim normal mode.        |
| `vimcmd_replace_one_symbol` | `'[❮](bold purple)'` | The format string used before the text input if the shell is in vim `replace_one` mode. |
| `vimcmd_replace_symbol`     | `'[❮](bold purple)'` | The format string used before the text input if the shell is in vim replace mode.       |
| `vimcmd_visual_symbol`      | `'[❮](bold yellow)'` | The format string used before the text input if the shell is in vim visual mode.        |
| `disabled`                  | `false`              | 禁用 `character` 组件。                                                                      |

### 变量

| 字段     | 示例 | 描述                                                                                                       |
| ------ | -- | -------------------------------------------------------------------------------------------------------- |
| symbol |    | A mirror of either `success_symbol`, `error_symbol`, `vimcmd_symbol` or `vimcmd_replace_one_symbol` etc. |

### 示例

#### With custom error shape {#with-custom-error-shape}

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[✗](bold red) '
```

#### Without custom error shape

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[➜](bold red) '
```

#### With custom vim shape

```toml
# ~/.config/starship.toml

[character]
vimcmd_symbol = '[V](bold green) '
```
