# Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a file with `.dart` extension
- The current directory contains a `.dart_tool` directory
- The current directory contains a `pubspec.yaml`, `pubspec.yml` or `pubspec.lock` file

### Opções

| Opções              | Padrão                                            | Descrição                                                                 |
| ------------------- | ------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`              | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                       | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🎯 '`                                           | Um formato de string que representa o simbolo do Dart                     |
| `detect_extensions` | `['dart']`                                        | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['.dart_tool']`                                  | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold blue'`                                     | O estilo do módulo.                                                       |
| `disabled`          | `false`                                           | Disables the `dart` module.                                               |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v2.8.4` | The version of `dart`             |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```
