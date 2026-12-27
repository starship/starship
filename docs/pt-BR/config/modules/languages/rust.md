# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
O módulo será mostrado se alguma das seguintes condições for atendida:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🦀 '`                              | Uma string que representa o simbolo do Rust                               |
| `detect_extensions` | `['rs']`                             | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['Cargo.toml']`                     | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold red'`                         | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `rust` module.                                               |

### Variáveis

| Variável  | Exemplo           | Descrição                                    |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | A versão do toolchain                        |
| symbol    |                   | Espelha o valor da opção `symbol`            |
| style\*   |                   | Espelha o valor da opção `style`             |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
