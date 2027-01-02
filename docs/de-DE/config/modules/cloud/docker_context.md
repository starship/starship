# Docker Context

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, and does not start with `unix://`.
The `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or `DOCKER_CONTEXT` environment variables
override the context in use. By default, `only_with_files` is `true`, so the module
is also only shown when the current directory contains a matching file.

### Optionen

| Option              | Standartwert                                                                                 | Beschreibung                                                                      |
| ------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | Das Format für das Modul.                                                         |
| `Symbol`            | `'🐳 '`                                                                                      | The symbol used before displaying the Docker context.                             |
| `only_with_files`   | `true`                                                                                       | Only show when there's a match                                                    |
| `detect_extensions` | `[]`                                                                                         | Which extensions should trigger this module (needs `only_with_files` to be true). |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Which filenames should trigger this module (needs `only_with_files` to be true).  |
| `detect_folders`    | `[]`                                                                                         | Which folders should trigger this module (needs `only_with_files` to be true).    |
| `style`             | `'blue bold'`                                                                                | Stil für dieses Modul.                                                            |
| `disabled`          | `false`                                                                                      | Disables the `docker_context` module.                                             |

### Variables

| Variable | Beispiel       | Beschreibung                          |
| -------- | -------------- | ------------------------------------- |
| context  | `test_context` | The current docker context            |
| Symbol   |                | Spiegelt den Wert der Option `symbol` |
| style\*  |                | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
