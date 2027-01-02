# Trabajos

The `jobs` module shows the current number of jobs running.
El módulo se mostrará sólo si hay tareas en segundo plano ejecutándose.
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

La funcionalidad por defecto es:

- 0 tareas -> No se muestra nada.
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING]
> This module is not supported on tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### Opciones

| Opción             | Predeterminado                | Descripción                                                              |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------ |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | El formato del módulo.                                                   |
| `simbol`           | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | El estilo del módulo.                                                    |
| `disabled`         | `false`                       | Disables the `jobs` module.                                              |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| número   | `1`     | El número de tareas                    |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style\*  |         | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplos

```toml
# ~/.config/starship.toml

[jobs]
symbol = '+ '
number_threshold = 4
symbol_threshold = 0
```

#### Changing process grouping behavior in fish

When using the Fish shell, Starship counts **job groups** instead of individual process IDs by default. This prevents overcounting when a pipeline has multiple processes but only one suspended group. To revert to the legacy PID-based counting, please add the following to your shell config:

```fish
set -g __starship_fish_use_job_groups "false"
```
