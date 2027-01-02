# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### Opções

| Opções              | Padrão                                                                                                                              | Descrição                                                                                                |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | O formato do módulo.                                                                                     |
| `version_format`    | `'v${raw}'`                                                                                                                         | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch`                                |
| `símbolo`           | `' '`                                                                                                                              | Uma string que representa o simbolo do Node.js.                                                          |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | Quais extensões devem ativar este módulo.                                                                |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | Quais nomes de arquivos devem ativar este módulo.                                                        |
| `detect_folders`    | `['node_modules']`                                                                                                                  | Quais pastas devem ativar este módulo.                                                                   |
| `style`             | `'bold green'`                                                                                                                      | O estilo do módulo.                                                                                      |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                            |
| `not_capable_style` | `'bold red'`                                                                                                                        | O estilo para o módulo quando a propriedade engine no package.json não coincide com a versão do Node.js. |

### Variáveis

| Variável        | Exemplo    | Descrição                                                                                                                                                 |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | Espelha o valor da opção `symbol`                                                                                                                         |
| style\*         |            | Mirrors the value of option `style`, or `not_capable_style` if `engines.node` rejects the installed version                                               |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
