# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### Opções

| Opções              | Padrão                                             | Descrição                                                                 |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                        | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🌳 '`                                            | O formato de string que representa o simbolo do Elm.                      |
| `detect_extensions` | `['elm']`                                          | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['elm-stuff']`                                    | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'cyan bold'`                                      | O estilo do módulo.                                                       |
| `disabled`          | `false`                                            | Disables the `elm` module.                                                |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| version  | `v0.19.1` | The version of `elm`              |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
