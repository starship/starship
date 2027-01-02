# OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Opções

| Opções     | Padrão                                        | Descrição                                            |
| ---------- | --------------------------------------------- | ---------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | O formato do módulo.                                 |
| `símbolo`  | `'☁️  '`                                      | O simbolo usado para exibir o OpenStack cloud atual. |
| `style`    | `'bold yellow'`                               | O estilo do módulo.                                  |
| `disabled` | `false`                                       | Disables the `openstack` module.                     |

### Variáveis

| Variável | Exemplo | Descrição                         |
| -------- | ------- | --------------------------------- |
| cloud    | `corp`  | O OpenStack cloud atual           |
| project  | `dev`   | O projeto OpenStack atual         |
| symbol   |         | Espelha o valor da opção `symbol` |
| style\*  |         | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
