# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
El módulo sólo se mostrará si un repositorio está actualmente en uso.

### Opciones

| Opción     | Predeterminado                   | Descripción                                                  |
| ---------- | -------------------------------- | ------------------------------------------------------------ |
| `simbol`   | `''`                             | El símbolo usado antes de mostrar el nombre del repositorio. |
| `style`    | `'bold yellow'`                  | El estilo del módulo.                                        |
| `format`   | `'vcsh [$symbol$repo]($style) '` | El formato del módulo.                                       |
| `disabled` | `false`                          | Disables the `vcsh` module.                                  |

### Variables

| Variable | Ejemplo                                     | Descripción                            |
| -------- | ------------------------------------------- | -------------------------------------- |
| repo     | `dotfiles` if in a VCSH repo named dotfiles | El nombre del repositorio activo       |
| symbol   |                                             | Refleja el valor de la opción `symbol` |
| style\*  | `black bold dimmed`                         | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
