# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Opsi

| Opsi       | Bawaan                                        | Deskripsi                                                      |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | Format dari modul.                                             |
| `symbol`   | `'☁️  '`                                      | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                               | Gaya penataan untuk modul.                                     |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### Variabel

| Variabel | Contoh | Deskripsi                        |
| -------- | ------ | -------------------------------- |
| cloud    | `corp` | The current OpenStack cloud      |
| project  | `dev`  | The current OpenStack project    |
| symbol   |        | Menyalin nilai dari opsi `style` |
| style\*  |        | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
