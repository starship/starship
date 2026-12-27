# Hostname

The `hostname` module shows the system hostname.

### Opciones

| Opción            | Predeterminado                         | Descripción                                                                                                                                              |
| ----------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | Mostrar sólo el nombre de host cuando esté conectado a una sesión SSH.                                                                                   |
| `ssh_symbol`      | `'🌐 '`                                | Una cadena de formato que representa el símbolo cuando se conecta a la sesión SSH.                                                                       |
| `trim_at`         | `'.'`                                  | Cadena en la que el nombre del host se corta, después de la primera coincidencia. `'.'` will stop after the first dot. `''` will disable any truncation. |
| `detect_env_vars` | `[]`                                   | Qué variable(s) de entorno deben activar este módulo.                                                                                                    |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | El formato del módulo.                                                                                                                                   |
| `style`           | `'negrita oscurecida verde'`           | El estilo del módulo.                                                                                                                                    |
| `disabled`        | `false`                                | Disables the `hostname` module.                                                                                                                          |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced.                               |

### Variables

| Variable        | Ejemplo    | Descripción                                                    |
| --------------- | ---------- | -------------------------------------------------------------- |
| nombre del host | `computer` | El nombre de host de la computadora                            |
| style\*         |            | Refleja el valor de la opción `style`                          |
| ssh_symbol      | `'🌏 '`    | El símbolo a representar cuando está conectado a la sesión SSH |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplos

#### Mostrar siempre el nombre del host

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
format = '[$ssh_symbol](bold blue) on [$hostname](bold red) '
trim_at = '.companyname.com'
disabled = false
```

#### Ocultar el nombre de host en sesiones remotas de tmux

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
