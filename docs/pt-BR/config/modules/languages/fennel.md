# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a file with the `.fnl` extension

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🧅 '`                              | The symbol used before displaying the version of fennel.                  |
| `style`             | `'bold green'`                       | O estilo do módulo.                                                       |
| `detect_extensions` | `['fnl']`                            | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                 | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `disabled`          | `true`                               | Disables the `fennel` module.                                             |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v1.2.1` | The version of `fennel`           |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[fennel]
symbol = '⫰ '
```
