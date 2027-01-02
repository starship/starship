# Azure

The `azure` module shows the current Azure Subscription. This is based on showing the name of the default subscription or the username, as defined in the `~/.azure/azureProfile.json` file.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Variável               | Padrão                                   | Descrição                                                                             |
| ---------------------- | ---------------------------------------- | ------------------------------------------------------------------------------------- |
| `format`               | `'on [$symbol($subscription)]($style) '` | O formato que o módulo Azure será renderizado.                                        |
| `símbolo`              | `'󰠅 '`                                  | O símbolo usado no formato.                                                           |
| `style`                | `'blue bold'`                            | O estilo usado no formato.                                                            |
| `disabled`             | `true`                                   | Disables the `azure` module.                                                          |
| `subscription_aliases` | `{}`                                     | Table of subscription name aliases to display instead of the Azure subscription name. |

### Exemplos

#### Exibir Nome da Assinatura

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = 'on [$symbol($subscription)]($style) '
symbol = '󰠅 '
style = 'blue bold'
```

#### Exibir Usuário

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = "on [$symbol($username)]($style) "
symbol = "󰠅 "
style = "blue bold"
```

#### Exibir Alias do Nome da Assinatura

```toml
# ~/.config/starship.toml

[azure]
disabled = false

[azure.subscription_aliases]
very-long-subscription-name = 'vlsn'
```
