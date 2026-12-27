# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Opções

| Opções              | Padrão                                         | Descrição                                                                 |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                    | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Quais pastas devem ativar este módulo.                                    |
| `símbolo`           | `'⌘ '`                                         | A format string representing the symbol of Haxe.                          |
| `style`             | `'bold fg:202'`                                | O estilo do módulo.                                                       |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                               |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v4.2.5` | The version of `haxe`             |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
