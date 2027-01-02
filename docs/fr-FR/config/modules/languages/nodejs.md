# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### Options

| Option              | Défaut                                                                                                                              | Description                                                                                                 |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | Format du module.                                                                                           |
| `version_format`    | `'v${raw}'`                                                                                                                         | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch`                              |
| `symbole`           | `' '`                                                                                                                              | Une chaîne de caractères représentant le symbole de Node.js.                                                |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | Les extensions qui déclenchent ce module.                                                                   |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | Les fichiers qui activent ce module.                                                                        |
| `detect_folders`    | `['node_modules']`                                                                                                                  | Les dossiers qui activent ce module.                                                                        |
| `style`             | `'bold green'`                                                                                                                      | Le style pour le module.                                                                                    |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                               |
| `not_capable_style` | `'bold red'`                                                                                                                        | Le style du module quand une propriété engines dans le package.json ne correspond pas à la version Node.js. |

### Variables

| Variable        | Exemple    | Description                                                                                                                                               |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbole         |            | Reflète la valeur de l'option `symbol`                                                                                                                    |
| style\*         |            | Mirrors the value of option `style`, or `not_capable_style` if `engines.node` rejects the installed version                                               |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
