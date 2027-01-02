# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### Options

| Option              | Défaut                                          | Description                                            |
| ------------------- | ----------------------------------------------- | ------------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                       |
| `version_format`    | `'v${raw}'`                                     | Le format de la version.                               |
| `symbole`           | `'🐃 '`                                         | Le symbole utilisé avant d’afficher la version de Buf. |
| `detect_extensions` | `[]`                                            | Les extensions qui déclenchent ce module.              |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | Les fichiers qui activent ce module.                   |
| `detect_folders`    | `[]`                                            | Les dossiers qui activent ce module.                   |
| `style`             | `'bold blue'`                                   | Le style pour le module.                               |
| `disabled`          | `false`                                         | Disables the `buf` module.                             |

### Variables

| Variable  | Exemple  | Description                            |
| --------- | -------- | -------------------------------------- |
| `version` | `v1.0.0` | The version of `buf`                   |
| `symbole` |          | Reflète la valeur de l'option `symbol` |
| `style`\* |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
