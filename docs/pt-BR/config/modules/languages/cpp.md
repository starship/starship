# CPP

The `cpp` module shows some information about your `C++` compiler. When enabled,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções              | Padrão                                                                           | Descrição                                                                 |
| ------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | A string de formato do módulo.                                            |
| `version_format`    | `'v${raw}'`                                                                      | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'C++ '`                                                                         | O símbolo utilizado antes de exibir os detalhes do compilador             |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                                                             | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                                                             | Quais pastas devem ativar este módulo.                                    |
| `comandos`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | Como detectar qual é o compilador                                         |
| `style`             | `'bold 149'`                                                                     | O estilo do módulo.                                                       |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                                |

### Variáveis

| Variável | Exemplo | Descrição                         |
| -------- | ------- | --------------------------------- |
| name     | clang++ | O nome do compilador              |
| version  | 13.0.0  | A versão do compilador            |
| symbol   |         | Espelha o valor da opção `symbol` |
| style    |         | Espelha o valor da opção `style`  |

### Comandos

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. Starship tentará executar cada comando até que obtenha um resultado no STDOUT.

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### Exemplo

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```
