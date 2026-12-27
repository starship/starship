# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Opciones

| Opción              | Predeterminado                                                                       | Descripción                                                                  |
| ------------------- | ------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                                                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🦕 '`                                                                              | Una cadena de formato que representa el símbolo de Deno                      |
| `detect_extensions` | `[]`                                                                                 | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                                                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'green bold'`                                                                       | El estilo del módulo.                                                        |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                                  |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.8.3` | The version of `deno`                  |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
