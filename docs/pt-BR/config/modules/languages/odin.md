# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### Opções

| Opções              | Padrão                               | Descrição                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                   |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `símbolo`           | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | O estilo do módulo.                                    |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | Quais extensões devem ativar este módulo.              |
| `detect_files`      | `[]`                                 | Quais nomes de arquivos devem ativar este módulo.      |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                 |

### Variáveis

| Variável | Exemplo       | Descrição                         |
| -------- | ------------- | --------------------------------- |
| version  | `dev-2024-03` | The version of `odin`             |
| symbol   |               | Espelha o valor da opção `symbol` |
| style\*  |               | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
