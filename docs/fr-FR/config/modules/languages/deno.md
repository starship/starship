# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Options

| Option              | Défaut                                                                               | Description                                                                    |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                                                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🦕 '`                                                                              | Une chaîne de caractères représentant le symbole de Deno                       |
| `detect_extensions` | `[]`                                                                                 | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                                                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'green bold'`                                                                       | Le style pour le module.                                                       |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                                    |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.8.3` | The version of `deno`                  |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
