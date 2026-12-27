# Hostname

The `hostname` module shows the system hostname.

### Opções

| Opções            | Padrão                                 | Descrição                                                                                                                                      |
| ----------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | Apenas exibe o hostname quando conectado em uma sessão SSH.                                                                                    |
| `ssh_symbol`      | `'🌐 '`                                | Uma formatação de string que representa o símbolo quando conectado à sessão SSH.                                                               |
| `trim_at`         | `'.'`                                  | String na qual vai truncar o hostname, após a primeira correspondência. `'.'` will stop after the first dot. `''` will disable any truncation. |
| `detect_env_vars` | `[]`                                   | Which environment variable(s) should trigger this module.                                                                                      |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | O formato do módulo.                                                                                                                           |
| `style`           | `'bold dimmed green'`                  | O estilo do módulo.                                                                                                                            |
| `disabled`        | `false`                                | Disables the `hostname` module.                                                                                                                |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced.                     |

### Variáveis

| Variável   | Exemplo    | Descrição                                                      |
| ---------- | ---------- | -------------------------------------------------------------- |
| hostname   | `computer` | O hostname do computador                                       |
| style\*    |            | Espelha o valor da opção `style`                               |
| ssh_symbol | `'🌏 '`    | O símbolo a ser representado quando conectado à uma sessão SSH |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplos

#### Always show the hostname

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
format = '[$ssh_symbol](bold blue) on [$hostname](bold red) '
trim_at = '.companyname.com'
disabled = false
```

#### Hide the hostname in remote tmux sessions

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
detect_env_vars = ['!TMUX', 'SSH_CONNECTION']
disabled = false
```

#### Replace the hostname with a nickname

```toml
# ~/.config/starship.toml
[hostname]
aliases = { "Max's MacBook Pro" = "home" }
```
