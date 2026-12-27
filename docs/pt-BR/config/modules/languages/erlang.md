# Erlang

The `erlang` module shows the currently installed version of [Erlang/OTP](https://erlang.org/doc/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `rebar.config` file.
- The current directory contains a `erlang.mk` file.

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `' '`                               | O símbolo usado antes de exibir a versão do erlang.                       |
| `style`             | `'bold red'`                         | O estilo do módulo.                                                       |
| `detect_extensions` | `[]`                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['rebar.config', 'erlang.mk']`      | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `disabled`          | `false`                              | Disables the `erlang` module.                                             |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| version  | `v22.1.3` | The version of `erlang`           |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[erlang]
format = 'via [e $version](bold red) '
```
