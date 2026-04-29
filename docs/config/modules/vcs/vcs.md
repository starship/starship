# VCS

> Note the module is enabled by default but **not** included in the default list because that would be a breaking change.
> Additionally, the exact format of the module may change in the future, for example to handle right-aligned prompt.

The `vcs` module displays the current active Version Control System (VCS).
The module will be shown only if a configured VCS is currently in use.

### Options

| Option           | Default                                                     | Description                                                 |
| ---------------- | ----------------------------------------------------------- | ----------------------------------------------------------- |
| `order`          | `["git", "jj", "hg", "pijul", "fossil"]`                    | The order in which to search VCSes.                         |
| `style_clean`    | `'bold green'`                                              | The style used when the VCS repository is in a clean state. |
| `style_dirty`    | `'bold yellow'`                                             | The style used when the VCS repository is in a dirty state. |
| `fossil_modules` | `"$fossil_branch$fossil_metrics"`                           | Modules to show when a Fossil repository is found.          |
| `git_modules`    | `"$git_branch$git_commit$git_state$git_metrics$git_status"` | Modules to show when a Git repository is found.             |
| `hg_modules`     | `"$hg_branch$hg_state"`                                     | Modules to show when a Mercurial repository is found.       |
| `jj_modules`     | `"$jj_bookmark$jj_change$jj_metrics$jj_status"`             | Modules to show when a Jujutsu repository is found.         |
| `pijul_modules`  | `"$pijul_channel"`                                          | Modules to show when a Pijul repository is found.           |
| `disabled`       | `false`                                                     | Disables the `vcs` module.                                  |

### Example

### Variables

| Variable | Description                                                                                   |
| -------- | --------------------------------------------------------------------------------------------- |
| style\*  | Mirrors the value of option `style_dirty` when the VCS is dirty, and `style_clean` otherwise. |

```toml
# ~/.config/starship.toml

[vcs]
# Will look for Git then Pijul if not found but not for other VCSes at all
order = [
  "git",
  "pijul",
]
# Any module (except `$vcs` itself to avoid infinite loops) can be included here
git_modules = "$git_branch${custom.foo}"

# See documentation for custom modules
[custom.foo]
command = 'echo foo'
detect_files = ['foo']
when = ''' test "$HOME" = "$PWD" '''
format = ' transcending [$output]($style)'
```
