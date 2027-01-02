# Jobs

The `jobs` module shows the current number of jobs running.
Le module ne sera affiché que s'il y a des tâches de fond.
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

Le fonctionnement par défaut est:

- 0 tâche -> Rien n’est affiché.
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING]
> This module is not supported on tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### Options

| Option             | Défaut                        | Description                                                              |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------ |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | Format du module.                                                        |
| `symbole`          | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | Le style pour le module.                                                 |
| `disabled`         | `false`                       | Disables the `jobs` module.                                              |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| number   | `1`     | Le nombre de tâches                    |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style\*  |         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemples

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
