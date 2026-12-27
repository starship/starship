# Shell

The `shell` module shows an indicator for currently used shell.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option                 | Défaut                    | Description                                                                                            |
| ---------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------ |
| `bash_indicator`       | `'bsh'`                   | Chaine de formatage utilisée pour représenter bash.                                                    |
| `fish_indicator`       | `'fsh'`                   | Chaine de formatage utilisée pour représenter fish.                                                    |
| `zsh_indicator`        | `'zsh'`                   | Chaine de formatage utilisée pour représenter zsh.                                                     |
| `powershell_indicator` | `'psh'`                   | Chaine de formatage utilisée pour représenter powershell.                                              |
| `pwsh_indicator`       |                           | A format string used to represent pwsh. The default value mirrors the value of `powershell_indicator`. |
| `ion_indicator`        | `'ion'`                   | Chaine de formatage utilisée pour représenter ion.                                                     |
| `elvish_indicator`     | `'esh'`                   | Chaine de formatage utilisée pour représenter elvish.                                                  |
| `tcsh_indicator`       | `'tsh'`                   | Chaine de formatage utilisée pour représenter tcsh.                                                    |
| `xonsh_indicator`      | `'xsh'`                   | Chaine de formatage utilisée pour représenter xonsh.                                                   |
| `cmd_indicator`        | `'cmd'`                   | Chaine de formatage utilisée pour représenter cmd.                                                     |
| `nu_indicator`         | `'nu'`                    | Chaine de formatage utilisée pour représenter nu.                                                      |
| `unknown_indicator`    | `''`                      | La valeur par défaut à afficher quand le shell est inconnu.                                            |
| `format`               | `'[$indicator]($style) '` | Format du module.                                                                                      |
| `style`                | `'white bold'`            | Le style pour le module.                                                                               |
| `disabled`             | `true`                    | Disables the `shell` module.                                                                           |

### Variables

| Variable  | Défaut | Description                                                |
| --------- | ------ | ---------------------------------------------------------- |
| indicator |        | Mirrors the value of `indicator` for currently used shell. |
| style\*   |        | Reflète la valeur de l'option `style`.                     |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemples

```toml
# ~/.config/starship.toml

[shell]
fish_indicator = '󰈺 '
powershell_indicator = '_'
unknown_indicator = 'mystery shell'
style = 'cyan bold'
disabled = false
```
