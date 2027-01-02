# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### Opciones

| Opción              | Predeterminado                     | Descripción                                                                               |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | El formato del módulo.                                                                    |
| `simbol`            | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | El estilo del módulo.                                                                     |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### Variables

| Variable | Ejemplo    | Descripción                            |
| -------- | ---------- | -------------------------------------- |
| proyecto | `starship` | El nombre actual del proyecto Meson    |
| symbol   | `🐏`       | Refleja el valor de la opción `symbol` |
| style\*  |            | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
