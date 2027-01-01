# Git Commit

> [!WARNING]
> Since starship v2 `$tag` is no longer included in the `git_commit` module.
> Please use the `git_tag` module instead.

The `git_commit` module shows the current commit hash of the repo in your current directory.

### Options

| Option               | Default                  | Description                                             |
| -------------------- | ------------------------ | ------------------------------------------------------- |
| `commit_hash_length` | `7`                      | The length of the displayed git commit hash.            |
| `format`             | `'[\($hash\)]($style) '` | The format for the module.                              |
| `style`              | `'bold green'`           | The style for the module.                               |
| `only_detached`      | `true`                   | Only show git commit hash when in detached `HEAD` state |
| `disabled`           | `false`                  | Disables the `git_commit` module.                       |

### Variables

| Variable | Example   | Description                         |
| -------- | --------- | ----------------------------------- |
| hash     | `b703eb3` | The current git commit hash         |
| style\*  |           | Mirrors the value of option `style` |

*: This variable can only be used as a part of a style string

### Example

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
```
