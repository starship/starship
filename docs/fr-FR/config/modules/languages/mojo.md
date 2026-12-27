# Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### Options

| Option              | Défaut                                | Description                                            |
| ------------------- | ------------------------------------- | ------------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'` | Format du module.                                      |
| `symbole`           | `'🔥 '`                               | The symbol used before displaying the version of Mojo. |
| `style`             | `'bold 208'`                          | Le style pour le module.                               |
| `disabled`          | `false`                               | Disables the `mojo` module.                            |
| `detect_extensions` | `['mojo', '🔥']`                      | Les extensions qui déclenchent ce module.              |
| `detect_files`      | `[]`                                  | Les fichiers qui activent ce module.                   |
| `detect_folders`    | `[]`                                  | Les dossiers qui activent ce module.                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `24.4.0` | The version of `mojo`                  |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```
