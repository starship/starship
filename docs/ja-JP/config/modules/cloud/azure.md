# Azure

The `azure` module shows the current Azure Subscription. This is based on showing the name of the default subscription or the username, as defined in the `~/.azure/azureProfile.json` file.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| 変数                     | デフォルト                                    | 説明                                                                                    |
| ---------------------- | ---------------------------------------- | ------------------------------------------------------------------------------------- |
| `format`               | `'on [$symbol($subscription)]($style) '` | Azure module のフォーマットです。                                                               |
| `記号`                   | `'󰠅 '`                                  | フォーマットで使用される記号です。                                                                     |
| `style`                | `'blue bold'`                            | フォーマットで使用されるスタイルです。                                                                   |
| `disabled`             | `true`                                   | Disables the `azure` module.                                                          |
| `subscription_aliases` | `{}`                                     | Table of subscription name aliases to display instead of the Azure subscription name. |

### 設定例

#### サブスクリプション名を表示

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = 'on [$symbol($subscription)]($style) '
symbol = '󰠅 '
style = 'blue bold'
```

#### ユーザー名を表示

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = "on [$symbol($username)]($style) "
symbol = "󰠅 "
style = "blue bold"
```

#### サブスクリプション名のエイリアスを表示

```toml
# ~/.config/starship.toml

[azure]
disabled = false

[azure.subscription_aliases]
very-long-subscription-name = 'vlsn'
```
