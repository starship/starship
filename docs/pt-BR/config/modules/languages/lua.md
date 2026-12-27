# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🌙 '`                              | Uma string que representa o simbolo do Lua.                               |
| `detect_extensions` | `['lua']`                            | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['.lua-version']`                   | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['lua']`                            | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold blue'`                        | O estilo do módulo.                                                       |
| `lua_binary`        | `'lua'`                              | Configura o binário lua que o Starship executa para pegar a versão.       |
| `disabled`          | `false`                              | Disables the `lua` module.                                                |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v5.4.0` | The version of `lua`              |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
