# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option              | Standartwert                           | Beschreibung                                            |
| ------------------- | -------------------------------------- | ------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | Das Format für das Modul.                               |
| `Symbol`            | `'direnv '`                            | The symbol used before displaying the direnv context.   |
| `style`             | `'bold bright-yellow'`                 | Stil für dieses Modul.                                  |
| `disabled`          | `true`                                 | Disables the `direnv` module.                           |
| `detect_extensions` | `[]`                                   | Which extensions should trigger this module.            |
| `detect_files`      | `['.envrc']`                           | Which filenames should trigger this module.             |
| `detect_folders`    | `[]`                                   | Which folders should trigger this module.               |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Which environment variables should trigger this module. |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.       |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not_allowed.   |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.        |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.        |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.    |

### Variables

| Variable | Beispiel            | Beschreibung                            |
| -------- | ------------------- | --------------------------------------- |
| loaded   | `loaded`            | Whether the current rc file is loaded.  |
| allowed  | `denied`            | Whether the current rc file is allowed. |
| rc_path  | `/home/test/.envrc` | The current rc file path.               |
| Symbol   |                     | Spiegelt den Wert der Option `style`.   |
| style\*  | `red bold`          | Spiegelt den Wert der Option `symbol`.  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
