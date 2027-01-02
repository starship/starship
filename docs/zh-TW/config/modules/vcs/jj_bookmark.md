# JJ Bookmark

The `jj_bookmark` module shows the [Jujutsu](https://docs.jj-vcs.dev/) bookmark when the current directory is in a Jujutsu repository.

It looks at `@ | @-` to find bookmarks and will prioritize displaying those of `@` (after filtering has been applied).

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with e.g. `order = ["jj", "git", "hg", "pijul", "fossil"]`

### 選項

| 選項                  | 預設                                                                                    | 說明                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `"on [$symbol$bookmark(@$remote)$diverged( \\(+$overflow_count others\\))]($style) "` | 此模組的格式。                                                                                 |
| `符號`                | `" "`                                                                                | The symbol used in the `$symbol` variable.                                              |
| `style`             | `"bold purple"`                                                                       | 這個模組的風格。                                                                                |
| `truncation_length` | `2^16-1`                                                                              | Truncates the bookmark's name and remote to `N` graphemes.                              |
| `truncation_symbol` | `"…"`                                                                                 | 用來指示分支名稱被縮減的符號。 You can use `''` for no symbol.                                         |
| `diverged_symbol`   | `"*"`                                                                                 | Symbol used in the `$diverged` variable in the local bookmark diverged from its remote. |
| `ignore_names`      | `[]`                                                                                  | A list of bookmark names to avoid displaying. Useful for `'master'` or `'main'`.        |
| `ignore_remotes`    | `[]`                                                                                  | A list of bookmark remotes to avoid displaying. Useful for `'upstream'` or `'fork'`.    |
| `disabled`          | `false`                                                                               | Disables the `jj_bookmark` module.                                                      |

### 變數

| 變數               | 範例       | 說明                                                             |
| ---------------- | -------- | -------------------------------------------------------------- |
| bookmark         | `main`   | The bookmark's name                                            |
| remote           | `origin` | The bookmark's remote, if any                                  |
| diverged\*       | `*`      | Set when the bookmark is tracked and divergent from its remote |
| overflow_count\* | `3`      | How many other bookmarks were found (and not ignored)          |
| symbol           |          | 對應 `symbol` 選項的設定值                                             |
| style\*\*        |          | 對應 `style` 選項的設定值                                              |

- \*: These variables are only set if there is cause: a tracked and divergent bookmark / a non-zero overflow count
- \*\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[jj_bookmark]
ignore_names = ["main", "master"]
diverged_symbol = "⇕"
```
