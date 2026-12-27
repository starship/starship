# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Opções

| Opções              | Padrão                                       | Descrição                                                                 |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                  | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'V '`                                       | Um formato de string que representa o simbolo do V                        |
| `detect_extensions` | `['v']`                                      | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                         | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'blue bold'`                                | O estilo do módulo.                                                       |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                              |

### Variáveis

| Variável | Exemplo | Descrição                         |
| -------- | ------- | --------------------------------- |
| version  | `v0.2`  | The version of `v`                |
| symbol   |         | Espelha o valor da opção `symbol` |
| style\*  |         | Espelha o valor da opção `style`  |

### Exemplo

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
