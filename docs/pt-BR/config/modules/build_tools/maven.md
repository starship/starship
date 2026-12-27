# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🅼 '`                              | A format string representing the symbol of Maven.                         |
| `detect_extensions` | `[]`                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['pom.xml']`                        | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['.mvn']`                           | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold bright-cyan'`                 | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `maven` module.                                              |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                       |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v3.2.0` | The version of `maven`            |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
