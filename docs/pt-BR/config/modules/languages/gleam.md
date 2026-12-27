# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'⭐ '`                               | A format string representing the symbol of Gleam.                         |
| `detect_extensions` | `['gleam']`                          | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['gleam.toml']`                     | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold #FFAFF3'`                     | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `gleam` module.                                              |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v1.0.0` | The version of `gleam`            |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
