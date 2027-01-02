# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                                      | Mô tả                                                          |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | Định dạng cho module.                                          |
| `symbol`   | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | Kiểu cho module.                                               |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### Các biến

| Biến    | Ví dụ  | Mô tả                         |
| ------- | ------ | ----------------------------- |
| cloud   | `corp` | The current OpenStack cloud   |
| project | `dev`  | The current OpenStack project |
| symbol  |        | Giá trị ghi đè của `style`    |
| style\* |        | Giá trị ghi đè của `style`    |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
