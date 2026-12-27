# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option              | Défaut                                 | Description                                           |
| ------------------- | -------------------------------------- | ----------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | Format du module.                                     |
| `symbole`           | `'direnv '`                            | The symbol used before displaying the direnv context. |
| `style`             | `'bold bright-yellow'`                 | Le style pour le module.                              |
| `disabled`          | `true`                                 | Disables the `direnv` module.                         |
| `detect_extensions` | `[]`                                   | Les extensions qui déclenchent ce module.             |
| `detect_files`      | `['.envrc']`                           | Les fichiers qui activent ce module.                  |
| `detect_folders`    | `[]`                                   | Les dossiers qui activent ce module.                  |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Les variables d’environnement qui activent ce module. |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.     |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not_allowed. |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.      |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.      |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.  |

### Variables

| Variable | Exemple             | Description                             |
| -------- | ------------------- | --------------------------------------- |
| loaded   | `loaded`            | Whether the current rc file is loaded.  |
| allowed  | `denied`            | Whether the current rc file is allowed. |
| rc_path  | `/home/test/.envrc` | The current rc file path.               |
| symbole  |                     | Reflète la valeur de l'option `symbol`. |
| style\*  | `red bold`          | Reflète la valeur de l'option `style`.  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
