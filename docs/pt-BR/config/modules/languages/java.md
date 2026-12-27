# Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### Opções

| Opções              | Padrão                                                                                                                | Descrição                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                                                                                           | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                                  | Quais pastas devem ativar este módulo.                                    |
| `símbolo`           | `'☕ '`                                                                                                                | Um formato de string que representa o simbolo do Java                     |
| `style`             | `'red dimmed'`                                                                                                        | O estilo do módulo.                                                       |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                               |

### Variáveis

| Variável | Exemplo | Descrição                         |
| -------- | ------- | --------------------------------- |
| version  | `v14`   | The version of `java`             |
| symbol   |         | Espelha o valor da opção `symbol` |
| style\*  |         | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
