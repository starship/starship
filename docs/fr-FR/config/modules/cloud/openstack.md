# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Options

| Option     | Défaut                                        | Description                                                    |
| ---------- | --------------------------------------------- | -------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | Format du module.                                              |
| `symbole`  | `'☁️  '`                                      | Le symbole utilisé avant d'afficher le cloud OpenStack actuel. |
| `style`    | `'bold yellow'`                               | Le style pour le module.                                       |
| `disabled` | `false`                                       | Disables the `openstack` module.                               |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| cloud    | `corp`  | Le cloud OpenStack courant             |
| project  | `dev`   | Le projet OpenStack courant            |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style\*  |         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
