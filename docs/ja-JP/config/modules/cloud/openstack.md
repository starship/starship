# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### オプション

| オプション      | デフォルト                                         | 説明                                                             |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | module のフォーマットです。                                              |
| `記号`       | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | モジュールのスタイルです。                                                  |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### 変数

| 変数      | 設定例    | 説明                            |
| ------- | ------ | ----------------------------- |
| cloud   | `corp` | The current OpenStack cloud   |
| project | `dev`  | The current OpenStack project |
| symbol  |        | オプション `symbol` の値をミラーする       |
| style\* |        | オプション `style` の値をミラーする        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
