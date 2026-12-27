# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### Options

| Option              | Défaut                                                                                                   | Description                                                                    |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | La chaîne de format pour le module.                                            |
| `version_format`    | `'v${raw}'`                                                                                              | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🐪 '`                                                                                                  | Le symbole utilisé avant d'afficher la version de Perl                         |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                                                                                     | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold 149'`                                                                                             | Le style pour le module.                                                       |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                                    |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v5.26.1` | The version of `perl`                  |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
