# Git status

The `git_status` module shows symbols representing the state of the repo in your
current directory.

> [!TIP]
> The Git Status module is very slow in Windows directories (for example under `/mnt/c/`) when in a WSL environment.
> You can disable the module or use the `windows_starship` option to use a Windows-native Starship executable to compute `git_status` for those paths.

### Opciones

| Opción                 | Predeterminado                                | Descripción                                                                                                 |
| ---------------------- | --------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `format`               | `'([\[$all_status$ahead_behind\]]($style) )'` | The default format for `git_status`                                                                         |
| `conflicted`           | `'='`                                         | The format shown when this branch has merge conflicts.                                                      |
| `ahead`                | `'⇡'`                                         | The format shown when this branch is ahead of the branch being tracked.                                     |
| `behind`               | `'⇣'`                                         | The format shown when this branch is behind the branch being tracked.                                       |
| `diverged`             | `'⇕'`                                         | The format shown when this branch has diverged from the branch being tracked.                               |
| `up_to_date`           | `''`                                          | The format shown when this branch is up to date with the branch being tracked.                              |
| `untracked`            | `'?'`                                         | The format shown when there are untracked files in the working directory.                                   |
| `stashed`              | `'\$'`                                        | The format shown when a stash exists for the local repository.                                              |
| `modified`             | `'!'`                                         | The format shown when there are file modifications in the working directory.                                |
| `staged`               | `'+'`                                         | The format shown when a new file has been added to the staging area.                                        |
| `renamed`              | `'»'`                                         | The format shown when a renamed file has been added to the staging area.                                    |
| `deleted`              | `'✘'`                                         | The format shown when a file's deletion has been added to the staging area.                                 |
| `typechanged`          | `""`                                          | The format shown when a file's type has been changed in the staging area.                                   |
| `style`                | `'bold red'`                                  | El estilo del módulo.                                                                                       |
| `ignore_submodules`    | `false`                                       | Ignorar cambios a los submódulos.                                                                           |
| `worktree_added`       | `""`                                          | The format shown when a new file has been added in the working directory.                                   |
| `worktree_deleted`     | `""`                                          | The format shown when a file has been deleted in the working directory.                                     |
| `worktree_modified`    | `""`                                          | The format shown when a file has been modified in the working directory.                                    |
| `worktree_typechanged` | `""`                                          | The format shown when a file's type has been changed in the working directory.                              |
| `index_added`          | `""`                                          | The format shown when a new file has been added to the staging area.                                        |
| `index_deleted`        | `""`                                          | The format shown when a file has been deleted from the staging area.                                        |
| `index_modified`       | `""`                                          | The format shown when a file has been modified in the staging area.                                         |
| `index_typechanged`    | `""`                                          | The format shown when a file's type has been changed in the staging area.                                   |
| `disabled`             | `false`                                       | Disables the `git_status` module.                                                                           |
| `windows_starship`     |                                               | Use this (Linux) path to a Windows Starship executable to render `git_status` when on Windows paths in WSL. |
| `use_git_executable`   | `false`                                       | Do not use `gitoxide` for computing the status, but use the `git` executable instead.                       |

### Variables

The following variables can be used in `format`:

| Variable               | Descripción                                                                                                   |
| ---------------------- | ------------------------------------------------------------------------------------------------------------- |
| `all_status`           | Shortcut for `$conflicted$stashed$deleted$renamed$modified$typechanged$staged$untracked`.                     |
| `ahead_behind`         | Displays `diverged`, `ahead`, `behind` or `up_to_date` format string based on the current status of the repo. |
| `conflicted`           | Displays `conflicted` when this branch has merge conflicts.                                                   |
| `untracked`            | Displays `untracked` when there are untracked files in the working directory.                                 |
| `stashed`              | Displays `stashed` when a stash exists for the local repository.                                              |
| `modified`             | Displays `modified` when there are file modifications in the working directory.                               |
| `staged`               | Displays `staged` when a new file has been added to the staging area.                                         |
| `renamed`              | Displays `renamed` when a renamed file has been added to the staging area.                                    |
| `deleted`              | Displays `deleted` when a file's deletion has been added to the staging area.                                 |
| `typechanged`          | Displays `typechanged` when a file's type has been changed in the staging area.                               |
| `worktree_added`       | Displays `worktree_added` when a new file has been added in the working directory.                            |
| `worktree_deleted`     | Displays `worktree_deleted` when a file's been deleted in the working directory.                              |
| `worktree_modified`    | Displays `worktree_modified` when a file's been modified in the working directory.                            |
| `worktree_typechanged` | Displays `worktree_typechanged` when a file's type has been changed in the working directory.                 |
| `index_added`          | Displays `index_added` when a new file has been added to the staging area.                                    |
| `index_deleted`        | Displays `index_deleted` when a file has been deleted from the staging area.                                  |
| `index_modified`       | Displays `index_modified` when a file has been modified in the staging area.                                  |
| `index_typechanged`    | Displays `index_typechanged` when a file's type has been changed in the staging area.                         |
| style\*                | Refleja el valor de la opción `style`                                                                         |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

The following variables can be used in `diverged`:

| Variable       | Descripción                                                    |
| -------------- | -------------------------------------------------------------- |
| `ahead_count`  | Número de confirmaciones por delante de la rama de seguimiento |
| `behind_count` | Número de confirmaciones detrás de la rama de seguimiento      |

The following variables can be used in `conflicted`, `ahead`, `behind`, `untracked`, `stashed`, `modified`, `staged`, `renamed`, `deleted`, `typechanged`, `worktree_added`, `worktree_deleted`, `worktree_modified`, `worktree_typechanged`, `index_added`, `index_deleted`, `index_modified`, and `index_typechanged`:

| Variable | Descripción                                                                         |
| -------- | ----------------------------------------------------------------------------------- |
| `count`  | Number of affected files, or commits for `ahead`/`behind`, or stashes for `stashed` |

### Ejemplo

```toml
# ~/.config/starship.toml

[git_status]
conflicted = '🏳'
ahead = '🏎💨'
behind = '😰'
diverged = '😵'
up_to_date = '✓'
untracked = '🤷'
stashed = '📦'
modified = '📝'
staged = '[++\($count\)](green)'
renamed = '👅'
deleted = '🗑'
```

Muestra el conteo delante/detrás de la rama que está siendo rastreada

```toml
# ~/.config/starship.toml

[git_status]
ahead = '⇡${count}'
diverged = '⇕⇡${ahead_count}⇣${behind_count}'
behind = '⇣${count}'
```

Usar el ejecutable de Starship de Windows en las rutas de Windows en WSL

```toml
# ~/.config/starship.toml

[git_status]
windows_starship = '/mnt/c/Users/username/scoop/apps/starship/current/starship.exe'
```
