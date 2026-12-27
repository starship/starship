# Mercurial Branch

The `hg_branch` module shows the active branch and topic of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções              | Padrão                                    | Descrição                                                                               |
| ------------------- | ----------------------------------------- | --------------------------------------------------------------------------------------- |
| `símbolo`           | `' '`                                    | O simbolo usado ante do marcador hg ou nome do braço do repositório no diretório atual. |
| `style`             | `'bold purple'`                           | O estilo do módulo.                                                                     |
| `format`            | `'on [$symbol$branch(:$topic)]($style) '` | O formato do módulo.                                                                    |
| `truncation_length` | `2^63 - 1`                                | Truncates the hg branch / topic name to `N` graphemes                                   |
| `truncation_symbol` | `'…'`                                     | O simbolo usado para indicar que o nome braço foi truncado.                             |
| `disabled`          | `true`                                    | Disables the `hg_branch` module.                                                        |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| branch   | `master`  | O braço mercurial ativo           |
| topic    | `feature` | The active mercurial topic        |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[hg_branch]
format = 'on [🌱 $branch](bold purple)'
truncation_length = 4
truncation_symbol = ''
```
