# OCaml

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### Opções

| Opções                    | Padrão                                                                   | Descrição                                                                 |
| ------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | A string de formato do módulo.                                            |
| `version_format`          | `'v${raw}'`                                                              | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`                 | `'🐫 '`                                                                  | O símbolo usado antes de exibir a versão do OCaml.                        |
| `global_switch_indicator` | `''`                                                                     | A string usada para representar a mudança global OPAM.                    |
| `local_switch_indicator`  | `'*'`                                                                    | A string usada para representar as mudanças locais do OPAM.               |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | Quais extensões devem ativar este módulo.                                 |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | Quais pastas devem ativar este módulo.                                    |
| `style`                   | `'bold yellow'`                                                          | O estilo do módulo.                                                       |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                                              |

### Variáveis

| Variável         | Exemplo      | Descrição                                                                                |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | O switch OPAM ativo                                                                      |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbol           |              | Espelha o valor da opção `symbol`                                                        |
| style\*          |              | Espelha o valor da opção `style`                                                         |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
