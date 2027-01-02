# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### 選項

| 選項         | 預設                                            | 說明                                                             |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | 此模組的格式。                                                        |
| `符號`       | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | 這個模組的風格。                                                       |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### 變數

| 變數      | 範例     | 說明                            |
| ------- | ------ | ----------------------------- |
| cloud   | `corp` | The current OpenStack cloud   |
| project | `dev`  | The current OpenStack project |
| symbol  |        | 對應 `symbol` 選項的設定值            |
| style\* |        | 對應 `style` 選項的設定值             |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
