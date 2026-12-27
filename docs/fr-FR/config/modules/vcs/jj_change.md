# JJ Change

The `jj_change` module shows the current [Jujutsu](https://docs.jj-vcs.dev/) change and optionally the underlying commit when the current directory is in a Jujutsu repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### Options

| Option                 | Défaut             | Description                                                               |
| ---------------------- | ------------------ | ------------------------------------------------------------------------- |
| `format`               | `"$change "`       | Format string for the module                                              |
| `prefix_style`         | `bold green`       | Value of the `$prefix_style` variable in the format string                |
| `suffix_style`         | `dimmed (atténué)` | Value of the `$suffix_style` variable in the format string                |
| `change_offset_style`  | `bold (gras)`      | Value of the `$change_offset_style` variable in the format string         |
| `change_hash_length`\* | `7`                | The length of the displayed change hash, when combining prefix and suffix |
| `commit_hash_length`\* | `7`                | The length of the displayed commit hash, when combining prefix and suffix |
| `disabled`             | `false`            | Disable the module                                                        |

\*: The length of `$<id>_prefix` will be `max(<id>_prefix.len(), <id>_hash_length)`, to ensure the shortest unique
prefix is always correctly displayed

### Variables

| Variable              | Exemple | Description                                                                                                                               |
| --------------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| change                |         | The full styled change at once: `[$change_prefix]($prefix_style)[$change_suffix]($suffix_style)([/$change_offset]($change_offset_style))` |
| change_prefix         | `vpo`   | Current change hash shortest unique prefix                                                                                                |
| change_suffix         | `vrqx`  | Current change hash, truncated to `change_hash_length` and after removing `change_prefix`                                                 |
| change_offset         | `2`     | Offset of the current change, if it is divergent                                                                                          |
| commit                |         | The full styled commit at once: `[$commit_prefix]($prefix_style)[$commit_suffix]($suffix_style)`                                          |
| commit_prefix         | `303`   | Current commit hash shortest unique prefix                                                                                                |
| commit_suffix         | `63e4`  | Current commit hash, truncated to `commit_hash_length` and after removing `commit_prefix`                                                 |
| prefix_style\*        |         | Mirrors the value of option `prefix_style`                                                                                                |
| suffix_style\*        |         | Mirrors the value of option `suffix_style`                                                                                                |
| change_offset_style\* |         | Mirrors the value of option `change_offset_style`                                                                                         |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[jj_change]
format = "($change:$commit) "
```
