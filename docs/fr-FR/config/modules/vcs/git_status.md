# Statut Git

The `git_status` module shows symbols representing the state of the repo in your
current directory.

> [!TIP]
> The Git Status module is very slow in Windows directories (for example under `/mnt/c/`) when in a WSL environment.
> You can disable the module or use the `windows_starship` option to use a Windows-native Starship executable to compute `git_status` for those paths.

### Options

| Option                 | Défaut                                        | Description                                                                                                 |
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
| `style`                | `'bold red'`                                  | Le style pour le module.                                                                                    |
| `ignore_submodules`    | `false`                                       | Ignorer les changements des sous-modules.                                                                   |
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

| Variable               | Description                                                                                                   |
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
| style\*                | Reflète la valeur de l'option `style`                                                                         |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

The following variables can be used in `diverged`:

| Variable       | Description                                       |
| -------------- | ------------------------------------------------- |
| `ahead_count`  | Nombre de commits en avance sur la branche suivie |
| `behind_count` | Nombre de commits en retard sur la branche suivie |

The following variables can be used in `conflicted`, `ahead`, `behind`, `untracked`, `stashed`, `modified`, `staged`, `renamed`, `deleted`, `typechanged`, `worktree_added`, `worktree_deleted`, `worktree_modified`, `worktree_typechanged`, `index_added`, `index_deleted`, `index_modified`, and `index_typechanged`:

| Variable | Description                                                                         |
| -------- | ----------------------------------------------------------------------------------- |
| `count`  | Number of affected files, or commits for `ahead`/`behind`, or stashes for `stashed` |

### Exemple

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

Afficher le nombre de commits en avance/en retard par rapport à la branche suivie

```toml
# ~/.config/starship.toml

[git_status]
ahead = '⇡${count}'
diverged = '⇕⇡${ahead_count}⇣${behind_count}'
behind = '⇣${count}'
```

Utiliser un exécutable Starship Windows pour les chemins Windows dans WSL

```toml
# ~/.config/starship.toml

[git_status]
windows_starship = '/mnt/c/Users/username/scoop/apps/starship/current/starship.exe'
```
