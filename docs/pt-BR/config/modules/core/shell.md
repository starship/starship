# Shell

The `shell` module shows an indicator for currently used shell.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções                 | Padrão                    | Descrição                                                                                              |
| ---------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------ |
| `bash_indicator`       | `'bsh'`                   | Uma string para representar o bash.                                                                    |
| `fish_indicator`       | `'fsh'`                   | Uma string usada para representar o fish.                                                              |
| `zsh_indicator`        | `'zsh'`                   | Uma string usada para representar o zsh.                                                               |
| `powershell_indicator` | `'psh'`                   | Uma string usada para representar o powershell.                                                        |
| `pwsh_indicator`       |                           | A format string used to represent pwsh. The default value mirrors the value of `powershell_indicator`. |
| `ion_indicator`        | `'ion'`                   | Uma string usada para representar o ion.                                                               |
| `elvish_indicator`     | `'esh'`                   | Uma string usada para representar o elvish.                                                            |
| `tcsh_indicator`       | `'tsh'`                   | Uma string usada para representar o tcsh.                                                              |
| `xonsh_indicator`      | `'xsh'`                   | Uma string usada para representar o xonsh.                                                             |
| `cmd_indicator`        | `'cmd'`                   | Uma string usada para representar o cmd.                                                               |
| `nu_indicator`         | `'nu'`                    | Uma string usada para representar o nu.                                                                |
| `unknown_indicator`    | `''`                      | Valor padrão para exibir quando o shell é desconhecido.                                                |
| `format`               | `'[$indicator]($style) '` | O formato do módulo.                                                                                   |
| `style`                | `'white bold'`            | O estilo do módulo.                                                                                    |
| `disabled`             | `true`                    | Disables the `shell` module.                                                                           |

### Variáveis

| Variável  | Padrão | Descrição                                                  |
| --------- | ------ | ---------------------------------------------------------- |
| indicator |        | Mirrors the value of `indicator` for currently used shell. |
| style\*   |        | Espelha o valor da opção `style`.                          |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplos

```toml
# ~/.config/starship.toml

[shell]
fish_indicator = '󰈺 '
powershell_indicator = '_'
unknown_indicator = 'mystery shell'
style = 'cyan bold'
disabled = false
```
