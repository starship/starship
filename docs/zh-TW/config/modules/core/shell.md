# Shell

The `shell` module shows an indicator for currently used shell.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                     | 預設                        | 說明                                                                               |
| ---------------------- | ------------------------- | -------------------------------------------------------------------------------- |
| `bash_indicator`       | `'bsh'`                   | 用來表示 bash 的格式化字串。                                                                |
| `fish_indicator`       | `'fsh'`                   | 用來表示 fish 的格式化字串。                                                                |
| `zsh_indicator`        | `'zsh'`                   | 用來表示 zsh 的格式化字串。                                                                 |
| `powershell_indicator` | `'psh'`                   | 用來表示 powershell 的格式化字串。                                                          |
| `pwsh_indicator`       |                           | 用來表示 pwsh 的格式化字串。 The default value mirrors the value of `powershell_indicator`. |
| `ion_indicator`        | `'ion'`                   | 用來表示 ion 的格式化字串。                                                                 |
| `elvish_indicator`     | `'esh'`                   | 用來表示 elvish 的格式化字串。                                                              |
| `tcsh_indicator`       | `'tsh'`                   | 用來表示 tcsh 的格式化字串。                                                                |
| `xonsh_indicator`      | `'xsh'`                   | 用來表示 xonsh 的格式化字串。                                                               |
| `cmd_indicator`        | `'cmd'`                   | A format string used to represent cmd.                                           |
| `nu_indicator`         | `'nu'`                    | A format string used to represent nu.                                            |
| `unknown_indicator`    | `''`                      | The default value to be displayed when the shell is unknown.                     |
| `format`               | `'[$indicator]($style) '` | 此模組的格式。                                                                          |
| `style`                | `'white bold'`            | 這個模組的風格。                                                                         |
| `disabled`             | `true`                    | Disables the `shell` module.                                                     |

### 變數

| 變數        | 預設 | 說明                                                         |
| --------- | -- | ---------------------------------------------------------- |
| indicator |    | Mirrors the value of `indicator` for currently used shell. |
| style\*   |    | Mirrors the value of option `style`.                       |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[shell]
fish_indicator = '󰈺 '
powershell_indicator = '_'
unknown_indicator = 'mystery shell'
style = 'cyan bold'
disabled = false
```
