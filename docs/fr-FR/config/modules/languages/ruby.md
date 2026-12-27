# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'💎 '`                              | Une chaîne de caractères représentant le symbole de Ruby.                      |
| `detect_extensions` | `['rb']`                             | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Les variables d’environnement qui activent ce module.                          |
| `style`             | `'bold red'`                         | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `ruby` module.                                                    |

### Variables

| Variable | Exemple  | Description                                 |
| -------- | -------- | ------------------------------------------- |
| version  | `v2.5.1` | The version of `ruby`                       |
| symbole  |          | Reflète la valeur de l'option `symbol`      |
| style\*  |          | Reflète la valeur de l'option `style`       |
| gemset   | `test`   | Optional, gets the current RVM gemset name. |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
