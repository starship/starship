# ローカルIP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション      | デフォルト                     | 説明                                  |
| ---------- | ------------------------- | ----------------------------------- |
| `ssh_only` | `true`                    | SSHセッションに接続されている場合にのみ、IPアドレスを表示します。 |
| `format`   | `'[$localipv4]($style) '` | module のフォーマットです。                   |
| `style`    | `'bold yellow'`           | モジュールのスタイルです。                       |
| `disabled` | `true`                    | Disables the `localip` module.      |

### 変数

| 変数        | 設定例          | 説明                     |
| --------- | ------------ | ---------------------- |
| localipv4 | 192.168.1.13 | プライマリIPv4アドレスが含まれています  |
| style\*   |              | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
