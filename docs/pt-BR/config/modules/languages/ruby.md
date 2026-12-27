# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
O módulo será mostrado se alguma das seguintes condições for atendida:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'💎 '`                              | Uma string que representa o simbolo do Ruby.                              |
| `detect_extensions` | `['rb']`                             | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Quais variáveis de ambiente devem ativar este módulo.                     |
| `style`             | `'bold red'`                         | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `ruby` module.                                               |

### Variáveis

| Variável | Exemplo  | Descrição                                   |
| -------- | -------- | ------------------------------------------- |
| version  | `v2.5.1` | The version of `ruby`                       |
| symbol   |          | Espelha o valor da opção `symbol`           |
| style\*  |          | Espelha o valor da opção `style`            |
| gemset   | `test`   | Optional, gets the current RVM gemset name. |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
