# Sudo

The `sudo` module displays if sudo credentials are currently cached.
Le module sera uniquement affiché si les identifiants sont en cache.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option             | Défaut                   | Description                                                                 |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | Le format du module                                                         |
| `symbole`          | `'🧙 '`                  | Le symbole affiché quand les identifiants sont en cache                     |
| `style`            | `'bold blue'`            | Le style pour le module.                                                    |
| `allow_windows`    | `false`                  | Puisque Windows n’a pas de sudo par défaut, désactivé par défaut.           |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style\*  |         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[sudo]
style = 'bold green'
symbol = '👩‍💻 '
disabled = false
```

```toml
# On windows
# $HOME\.config\starship\config.toml

[sudo]
allow_windows = true
disabled = false
```
