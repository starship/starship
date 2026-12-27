# JJ Status

The `jj_status` module shows symbols representing the state of the [Jujutsu](https://docs.jj-vcs.dev/) repo in your current directory.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### 選項

| 選項                    | 預設                        | 說明                                                                         |
| --------------------- | ------------------------- | -------------------------------------------------------------------------- |
| `format`              | `'([\[$all\]]($style) )'` | The default format for `jj_status`.                                        |
| `conflicted`          | `'!'`                     | The format shown when the current change or a parent has merge conflicts.  |
| `description_empty`   | `'◌'`                     | The format shown when the current change has no description.               |
| `description_present` | `''`                      | The format shown when the current change has a description.                |
| `hidden`              | `''`                      | The format shown when the current change is hidden.                        |
| `immutable`           | `'◆'`                     | The format shown when the current change is immutable.                     |
| `added`               | `'+'`                     | The format shown when a new file has been added in the working directory.  |
| `copied`              | `'='`                     | The format shown when a new file has been copied in the working directory. |
| `deleted`             | `'✘'`                     | The format shown when a file has been deleted in the working directory.    |
| `modified`            | `'~'`                     | The format shown when a file has been modified in the working directory.   |
| `renamed`             | `'»'`                     | The format shown when a file has been renamed in the working directory.    |
| `style`               | `'bold red'`              | 這個模組的風格。                                                                   |
| `disabled`            | `false`                   | Disables the `jj_status` module.                                           |

### 變數

The following variables can be used in `format`:

| 變數           | 說明                                                                                             |
| ------------ | ---------------------------------------------------------------------------------------------- |
| `all`        | Shortcut for `$conflicted$description$hidden$immutable$added$copied$deleted$modified$renamed`. |
| `conflicted` | Displays `conflicted` when the current change or a parent has merge conflicts.                 |
| `說明`         | Displays `description_empty` or `description_present` accordingly.                             |
| `hidden`     | Displays `hidden` when the current change is hidden.                                           |
| `immutable`  | Displays `immutable` when the current change is immutable.                                     |
| `added`      | Displays `added` when a file has been added in the working directory.                          |
| `copied`     | Displays `copied` when a file has been copied in the working directory.                        |
| `deleted`    | Displays `deleted` when a file has been deleted in the working directory.                      |
| `modified`   | Displays `modified` when a file has been modified in the working directory.                    |
| `renamed`    | Displays `renamed` when a file has been renamed in the working directory.                      |
| style\*      | Mirrors the value of option `style`.                                                           |

\*: 此變數僅能用於 style 字串的一部分

The following variable can be used in `added`, `copied`, `deleted`, `modified` and `renamed`:

| 變數      | 說明                       |
| ------- | ------------------------ |
| `count` | Show the number of files |

### 範例

Show symbols:

```toml
# ~/.config/starship.toml

[jj_status]
conflicted = '🏳'
description_present = ""
hidden = '🥷'
immutable = '🔒'
added = '📦'
deleted = '🗑'
modified = '📝'
renamed = '👅'
```

Add `count` to symbols supporting it:

```toml
# ~/.config/starship.toml

[jj_status]
added = "+$count"
copied = "=$count"
deleted = "✘$count"
modified = "~$count"
renamed = "»$count"
```
