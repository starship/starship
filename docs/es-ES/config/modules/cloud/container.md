# Contenedor

The `container` module displays a symbol and container name, if inside a container.

### Opciones

| Opción     | Predeterminado                   | Descripción                                                      |
| ---------- | -------------------------------- | ---------------------------------------------------------------- |
| `simbol`   | `'⬢'`                            | El símbolo mostrado, cuando se encuentra dentro de un contenedor |
| `style`    | `'bold red dimmed'`              | El estilo del módulo.                                            |
| `format`   | `'[$symbol \[$name\]]($style) '` | El formato del módulo.                                           |
| `disabled` | `false`                          | Disables the `container` module.                                 |

### Variables

| Variable | Ejemplo             | Descripción                            |
| -------- | ------------------- | -------------------------------------- |
| name     | `fedora-toolbox:35` | El nombre del contenedor               |
| symbol   |                     | Refleja el valor de la opción `symbol` |
| style\*  |                     | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
