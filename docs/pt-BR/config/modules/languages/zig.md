# Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
O módulo será mostrado se alguma das seguintes condições for atendida:

- The current directory contains a `.zig` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'↯ '`                               | O símbolo usado antes de exibir a versão do Zig.                          |
| `style`             | `'bold yellow'`                      | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `zig` module.                                                |
| `detect_extensions` | `['zig']`                            | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                 | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v0.6.0` | The version of `zig`              |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```
