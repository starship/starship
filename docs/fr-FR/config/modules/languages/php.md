# PHP

The `php` module shows the currently installed version of [PHP](https://www.php.net/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `composer.json` file
- The current directory contains a `.php-version` file
- The current directory contains a `.php` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🐘 '`                              | Le symbole utilisé avant d'afficher la version de PHP.                         |
| `detect_extensions` | `['php']`                            | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['composer.json', '.php-version']`  | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'147 bold'`                         | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `php` module.                                                     |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v7.3.8` | The version of `php`                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[php]
format = 'via [🔹 $version](147 bold) '
```
