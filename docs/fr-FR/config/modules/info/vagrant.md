# Vagrant

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `Vagrantfile` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'⍱ '`                               | Une chaîne de caractères représentant le symbole de Vagrant.                   |
| `detect_extensions` | `[]`                                 | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Vagrantfile']`                    | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'cyan bold'`                        | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `vagrant` module.                                                 |

### Variables

| Variable | Exemple          | Description                            |
| -------- | ---------------- | -------------------------------------- |
| version  | `Vagrant 2.2.10` | The version of `Vagrant`               |
| symbole  |                  | Reflète la valeur de l'option `symbol` |
| style\*  |                  | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[vagrant]
format = 'via [⍱ $version](bold white) '
```
