# Git Tag

The `git_tag` module shows the tag of the repo in your current directory, on branches and detached HEADs.
It is disabled by default. By default, only tags pointing at the current commit are shown.

### Options

| Option           | Default                    | Description                                                                                                                                         |
| ---------------- | -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`         | `'[$symbol$tag]($style) '` | The format for the module.                                                                                                                          |
| `style`          | `'bold green'`             | The style for the module.                                                                                                                           |
| `symbol`         | `'🏷  '`                    | The symbol displayed before the tag.                                                                                                                |
| `max_candidates` | `0`                        | How many candidate tags to consider. Zero only allows exact matches; a positive value also allows tags on ancestors along the first-parent history. |
| `only_detached`  | `false`                    | Only show the tag when in detached `HEAD` state.                                                                                                    |
| `disabled`       | `true`                     | Disables the `git_tag` module.                                                                                                                      |

### Variables

| Variable | Example  | Description                           |
| -------- | -------- | ------------------------------------- |
| tag      | `v1.0.0` | The tag name.                         |
| symbol   |          | Mirrors the value of option `symbol`. |
| style\*  |          | Mirrors the value of option `style`.  |

*: This variable can only be used as a part of a style string

### Example

```toml
# ~/.config/starship.toml

[git_tag]
disabled = false
symbol = '🔖 '
```

To migrate from tag display in `git_commit`, remove `$tag` from its format and add `$git_tag` to any custom prompt format.
Move `tag_symbol` and `tag_max_candidates` from `[git_commit]` to `symbol` and `max_candidates` in `[git_tag]`, and replace `tag_disabled = false` with `disabled = false`.
The `git_commit.only_detached` option only controls the commit hash. Set `git_tag.only_detached = true` to restrict tags to detached HEADs as well.
