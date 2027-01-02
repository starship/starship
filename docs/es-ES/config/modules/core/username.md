# Username

The `username` module shows active user's username.
El módulo se mostrará si se cumplen alguna de las siguientes condiciones:

- El usuario actual es root/admin
- El usuario actual no es el mismo que el que está conectado
- El usuario está actualmente conectado como una sesión SSH
- The variable `show_always` is set to true
- A non-negated entry in `detect_env_vars` names an environment variable that is set; a negated entry suppresses this module when that environment variable is set

> [!TIP]
> SSH connection is detected by checking environment variables
> `SSH_CONNECTION`, `SSH_CLIENT`, and `SSH_TTY`. Si tu host SSH no configura estas variables, una solución es establecer una de ellas con un valor tonto.

### Opciones

| Opción            | Predeterminado          | Descripción                                           |
| ----------------- | ----------------------- | ----------------------------------------------------- |
| `style_root`      | `'bold red'`            | El estilo usado cuando el usuario es root/admin.      |
| `style_user`      | `'bold yellow'`         | El estilo usado para usuarios no root.                |
| `detect_env_vars` | `[]`                    | Qué variable(s) de entorno deben activar este módulo. |
| `format`          | `'[$user]($style) in '` | El formato del módulo.                                |
| `show_always`     | `false`                 | Always shows the `username` module.                   |
| `disabled`        | `false`                 | Disables the `username` module.                       |
| `aliases`         | `{}`                    | Translate system usernames to something else.         |

### Variables

| Variable | Ejemplo      | Descripción                                                                                 |
| -------- | ------------ | ------------------------------------------------------------------------------------------- |
| `style`  | `'red bold'` | Mirrors the value of option `style_root` when root is logged in and `style_user` otherwise. |
| `user`   | `'matchai'`  | El ID de usuario conectado actualmente.                                                     |

### Ejemplo

#### Always show the username

```toml
# ~/.config/starship.toml

[username]
style_user = 'white bold'
style_root = 'black bold'
format = 'user: [$user]($style) '
disabled = false
show_always = true
aliases = { "corpuser034g" = "matchai" }
```
