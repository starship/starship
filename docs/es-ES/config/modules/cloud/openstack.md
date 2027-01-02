# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Opciones

| Opción     | Predeterminado                                | Descripción                                                 |
| ---------- | --------------------------------------------- | ----------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | El formato del módulo.                                      |
| `simbol`   | `'☁️  '`                                      | El símbolo usado antes de mostrar la nube OpenStack actual. |
| `style`    | `'bold yellow'`                               | El estilo del módulo.                                       |
| `disabled` | `false`                                       | Disables the `openstack` module.                            |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| nube     | `corp`  | La nube OpenStack actual               |
| proyecto | `dev`   | El actual proyecto OpenStack           |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style\*  |         | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
