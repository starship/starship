# Azure

The `azure` module shows the current Azure Subscription. This is based on showing the name of the default subscription or the username, as defined in the `~/.azure/azureProfile.json` file.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Variable               | Predeterminado                           | Descripción                                                                                         |
| ---------------------- | ---------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `format`               | `'on [$symbol($subscription)]($style) '` | El formato para renderizar el módulo Azure.                                                         |
| `simbol`               | `'󰠅 '`                                  | El símbolo utilizado en el formato.                                                                 |
| `style`                | `'blue bold'`                            | El estilo utilizado en el formato.                                                                  |
| `disabled`             | `true`                                   | Disables the `azure` module.                                                                        |
| `subscription_aliases` | `{}`                                     | Tabla de alias de nombres de suscripción para mostrar además del nombre de la suscripción de Azure. |

### Ejemplos

#### Mostrar el nombre de la suscripción

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = 'on [$symbol($subscription)]($style) '
symbol = '󰠅 '
style = 'blue bold'
```

#### Mostrar el nombre de usuario

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = "on [$symbol($username)]($style) "
symbol = "󰠅 "
style = "blue bold"
```

#### Mostrar alias del nombre de la suscripción

```toml
# ~/.config/starship.toml

[azure.subscription_aliases]
very-long-subscription-name = 'vlsn'
```
