# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción              | Predeterminado                         | Descripción                                                       |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | El formato del módulo.                                            |
| `simbol`            | `'direnv '`                            | The symbol used before displaying the direnv context.             |
| `style`             | `'bold bright-yellow'`                 | El estilo del módulo.                                             |
| `disabled`          | `true`                                 | Disables the `direnv` module.                                     |
| `detect_extensions` | `[]`                                   | Qué extensiones deberían activar este módulo.                     |
| `detect_files`      | `['.envrc']`                           | Qué nombres de archivo deberían activar este módulo.              |
| `detect_folders`    | `[]`                                   | Qué carpetas deberían activar este módulo.                        |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Qué variables de entorno deben activar este módulo.               |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.                 |
| `not_allowed_msg`   | `'no permitido'`                       | El mensaje que se muestra cuando un archivo rc no está permitido. |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.                  |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.                  |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.              |

### Variables

| Variable | Ejemplo             | Descripción                             |
| -------- | ------------------- | --------------------------------------- |
| cargado  | `loaded`            | Whether the current rc file is loaded.  |
| allowed  | `denied`            | Whether the current rc file is allowed. |
| rc_path  | `/home/test/.envrc` | The current rc file path.               |
| symbol   |                     | Refleja el valor de la opción `symbol`. |
| style\*  | `red bold`          | Refleja el valor de la opción `style`.  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
