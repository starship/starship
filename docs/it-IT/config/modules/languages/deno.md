# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Opzioni

| Opzione             | Default                                                                              | Descrizione                                                                       |
| ------------------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                                                                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🦕 '`                                                                              | A format string representing the symbol of Deno                                   |
| `detect_extensions` | `[]`                                                                                 | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                                                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'green bold'`                                                                       | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                                       |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v1.8.3` | The version of `deno`                |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

### Esempio

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
