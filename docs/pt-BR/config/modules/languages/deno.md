# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Opções

| Opções              | Padrão                                                                               | Descrição                                                                 |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                                                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🦕 '`                                                                              | Um formato de string que representa o simbolo do Deno                     |
| `detect_extensions` | `[]`                                                                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                                                                 | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'green bold'`                                                                       | O estilo do módulo.                                                       |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                               |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v1.8.3` | The version of `deno`             |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

### Exemplo

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
