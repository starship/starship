# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Options

| Option     | Default                                       | Description                                                    |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | The format for the module.                                     |
| `기호`       | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | The style for the module.                                      |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### Variables

|         | 예시     | Description                          |
| ------- | ------ | ------------------------------------ |
| cloud   | `corp` | The current OpenStack cloud          |
| project | `dev`  | The current OpenStack project        |
| 기호      |        | Mirrors the value of option `symbol` |
| style\* |        | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### 예시

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
