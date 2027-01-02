# Sudo

The `sudo` module displays if sudo credentials are currently cached.
El módulo solo se mostrará si las credenciales están guardadas en caché.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción             | Predeterminado           | Descripción                                                                      |
| ------------------ | ------------------------ | -------------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | El formato del módulo                                                            |
| `simbol`           | `'🧙 '`                  | El símbolo mostrado cuando las credenciales se almacenan en caché                |
| `style`            | `'bold blue'`            | El estilo del módulo.                                                            |
| `allow_windows`    | `false`                  | Como Windows no tiene sudo por defecto, el valor por defecto está deshabilitado. |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                      |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`.      |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style\*  |         | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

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
