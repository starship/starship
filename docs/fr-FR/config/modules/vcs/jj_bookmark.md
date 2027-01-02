# JJ Bookmark

The `jj_bookmark` module shows the [Jujutsu](https://docs.jj-vcs.dev/) bookmark when the current directory is in a Jujutsu repository.

It looks at `@ | @-` to find bookmarks and will prioritize displaying those of `@` (after filtering has been applied).

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with e.g. `order = ["jj", "git", "hg", "pijul", "fossil"]`

### Options

| Option              | Défaut                                                                                | Description                                                                                          |
| ------------------- | ------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `format`            | `"on [$symbol$bookmark(@$remote)$diverged( \\(+$overflow_count others\\))]($style) "` | Format du module.                                                                                    |
| `symbole`           | `" "`                                                                                | The symbol used in the `$symbol` variable.                                                           |
| `style`             | `"bold purple"`                                                                       | Le style pour le module.                                                                             |
| `truncation_length` | `2^16-1`                                                                              | Truncates the bookmark's name and remote to `N` graphemes.                                           |
| `truncation_symbol` | `"…"`                                                                                 | Le symbole utilisé pour indiquer qu'un nom de branche a été tronqué. You can use `''` for no symbol. |
| `diverged_symbol`   | `"*"`                                                                                 | Symbol used in the `$diverged` variable in the local bookmark diverged from its remote.              |
| `ignore_names`      | `[]`                                                                                  | A list of bookmark names to avoid displaying. Useful for `'master'` or `'main'`.                     |
| `ignore_remotes`    | `[]`                                                                                  | A list of bookmark remotes to avoid displaying. Useful for `'upstream'` or `'fork'`.                 |
| `disabled`          | `false`                                                                               | Disables the `jj_bookmark` module.                                                                   |

### Variables

| Variable         | Exemple  | Description                                                    |
| ---------------- | -------- | -------------------------------------------------------------- |
| bookmark         | `main`   | The bookmark's name                                            |
| remote           | `origin` | The bookmark's remote, if any                                  |
| diverged\*       | `*`      | Set when the bookmark is tracked and divergent from its remote |
| overflow_count\* | `3`      | How many other bookmarks were found (and not ignored)          |
| symbole          |          | Reflète la valeur de l'option `symbol`                         |
| style\*\*        |          | Reflète la valeur de l'option `style`                          |

- \*: These variables are only set if there is cause: a tracked and divergent bookmark / a non-zero overflow count
- \*\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[jj_bookmark]
ignore_names = ["main", "master"]
diverged_symbol = "⇕"
```
