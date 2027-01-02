# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### 配置项

| 选项         | 默认值                                           | 描述                                                             |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | 组件格式化模板。                                                       |
| `符号`       | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | 此组件的样式。                                                        |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### 变量

| 字段      | 示例     | 描述                                   |
| ------- | ------ | ------------------------------------ |
| cloud   | `corp` | The current OpenStack cloud          |
| project | `dev`  | The current OpenStack project        |
| symbol  |        | Mirrors the value of option `symbol` |
| style\* |        | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
