# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Opções

| Opções              | Padrão                                   | Descrição                                                                 |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                              | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['.metals']`                            | Quais pastas devem ativar este módulo.                                    |
| `símbolo`           | `'🆂 '`                                  | Uma string que representa o simbolo do Scala.                             |
| `style`             | `'red bold'`                             | O estilo do módulo.                                                       |
| `disabled`          | `false`                                  | Disables the `scala` module.                                              |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `2.13.5` | The version of `scala`            |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
