# Métricas de Git

The `git_metrics` module will show the number of added and deleted lines in
the current git repository.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción               | Predeterminado                                               | Descripción                                                                                                                   |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | El estilo para el recuento añadido.                                                                                           |
| `deleted_style`      | `'bold red'`                                                 | El estilo para el recuento eliminado.                                                                                         |
| `only_nonzero_diffs` | `true`                                                       | Mostrar sólo el estado de los elementos cambiados.                                                                            |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | El formato del módulo.                                                                                                        |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                            |
| `ignore_submodules`  | `false`                                                      | Ignorar cambios a los submódulos                                                                                              |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### Variables

| Variable        | Ejemplo | Descripción                                 |
| --------------- | ------- | ------------------------------------------- |
| añadido         | `1`     | El número actual de líneas añadidas         |
| eliminado       | `2`     | El número actual de líneas eliminadas       |
| added_style\*   |         | Mirrors the value of option `added_style`   |
| deleted_style\* |         | Mirrors the value of option `deleted_style` |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
