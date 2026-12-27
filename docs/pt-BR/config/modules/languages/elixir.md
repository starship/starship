# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `mix.exs` file.

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo elixir.                                               |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'💧 '`                              | O símbolo usado na frente da versão do Elixir ou Erlang.                  |
| `detect_extensions` | `[]`                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['mix.exs']`                        | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold purple'`                      | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `elixir` module.                                             |

### Variáveis

| Variável    | Exemplo | Descrição                         |
| ----------- | ------- | --------------------------------- |
| version     | `v1.10` | The version of `elixir`           |
| otp_version |         | The otp version of `elixir`       |
| symbol      |         | Espelha o valor da opção `symbol` |
| style\*     |         | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
