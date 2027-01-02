# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### Opciones

| Opción              | Predeterminado                                                                                                                      | Descripción                                                                                                     |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | El formato del módulo.                                                                                          |
| `version_format`    | `'v${raw}'`                                                                                                                         | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch`                                    |
| `simbol`            | `' '`                                                                                                                              | Una cadena de formato que representa el símbolo de Node.js.                                                     |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | Qué extensiones deberían activar este módulo.                                                                   |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | Qué nombres de archivo deberían activar este módulo.                                                            |
| `detect_folders`    | `['node_modules']`                                                                                                                  | Qué carpetas deberían activar este módulo.                                                                      |
| `style`             | `'bold green'`                                                                                                                      | El estilo del módulo.                                                                                           |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                                   |
| `not_capable_style` | `'bold red'`                                                                                                                        | El estilo para el módulo cuando una propiedad de motores en package.json no coincide con la versión de Node.js. |

### Variables

| Variable        | Ejemplo    | Descripción                                                                                                                                               |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | Refleja el valor de la opción `symbol`                                                                                                                    |
| style\*         |            | Mirrors the value of option `style`, or `not_capable_style` if `engines.node` rejects the installed version                                               |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
