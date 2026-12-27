# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### Opções

| Opções              | Padrão                                        | Descrição                                                                 |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                   | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'<=> '`                                      | O símbolo usado antes de exibir a versão do PureScript.                   |
| `detect_extensions` | `['purs']`                                    | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                          | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold white'`                                | O estilo do módulo.                                                       |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                         |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `0.13.5` | The version of `purescript`       |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
