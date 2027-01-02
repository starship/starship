# 文字

The `character` module shows a character (usually an arrow) beside where the text
is entered in your terminal.

characterは、最後のコマンドが成功したかどうかを示します。表し方は下記の2つです。

- changing color (`red`/`green`)
- changing shape (`❯`/`✖`)

デフォルトでは、色だけが変更されます。 If you also want to change its shape take a
look at [this example](#with-custom-error-shape).

> [!WARNING]
> The legacy `vicmd_symbol` alias has been removed. Use `vimcmd_symbol` instead.

> [!WARNING]
> `vimcmd_symbol` is only supported in cmd, fish, PowerShell, pwsh and zsh.
> `vimcmd_replace_one_symbol`, `vimcmd_replace_symbol`, and `vimcmd_visual_symbol`
> are only supported in fish due to [upstream issues with mode detection in zsh](https://github.com/starship/starship/issues/625#issuecomment-732454148).

### オプション

| オプション                       | デフォルト                | 説明                                                                                      |
| --------------------------- | -------------------- | --------------------------------------------------------------------------------------- |
| `format`                    | `'$symbol '`         | テキスト入力の前に使用されるフォーマット文字列。                                                                |
| `success_symbol`            | `'[❯](bold green)'`  | 前のコマンドが成功した場合にテキスト入力の前に使用されるフォーマット文字列です。                                                |
| `error_symbol`              | `'[❯](bold red)'`    | 前のコマンドが失敗した場合にテキスト入力の前に使用されるフォーマット文字列です。                                                |
| `vimcmd_symbol`             | `'[❮](bold green)'`  | シェルがvimノーマルモードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                            |
| `vimcmd_replace_one_symbol` | `'[❮](bold purple)'` | The format string used before the text input if the shell is in vim `replace_one` mode. |
| `vimcmd_replace_symbol`     | `'[❮](bold purple)'` | シェルがvimの置換モードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                             |
| `vimcmd_visual_symbol`      | `'[❮](bold yellow)'` | シェルがvimビジュアルモードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                           |
| `disabled`                  | `false`              | Disables the `character` module.                                                        |

### 変数

| 変数     | 設定例 | 説明                                                                                                       |
| ------ | --- | -------------------------------------------------------------------------------------------------------- |
| symbol |     | A mirror of either `success_symbol`, `error_symbol`, `vimcmd_symbol` or `vimcmd_replace_one_symbol` etc. |

### 設定例

#### With custom error shape {#with-custom-error-shape}

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[✗](bold red) '
```

#### エラーの形状をカスタムしない

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[➜](bold red) '
```

#### vimの形状をカスタムする

```toml
# ~/.config/starship.toml

[character]
vimcmd_symbol = '[V](bold green) '
```
