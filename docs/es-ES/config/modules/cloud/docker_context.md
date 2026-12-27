# Contexto de Docker

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, or if the `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or
`DOCKER_CONTEXT` environment variables are set (as they are meant to override
the context in use).

### Opciones

| Opción              | Predeterminado                                                                               | Descripción                                                                       |
| ------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | El formato del módulo.                                                            |
| `simbol`            | `'🐳 '`                                                                                      | El símbolo usado antes de mostrar el contexto de Docker.                          |
| `only_with_files`   | `true`                                                                                       | Mostrar solo cuando haya una coincidencia                                         |
| `detect_extensions` | `[]`                                                                                         | Which extensions should trigger this module (needs `only_with_files` to be true). |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Which filenames should trigger this module (needs `only_with_files` to be true).  |
| `detect_folders`    | `[]`                                                                                         | Which folders should trigger this module (needs `only_with_files` to be true).    |
| `style`             | `'blue bold'`                                                                                | El estilo del módulo.                                                             |
| `disabled`          | `false`                                                                                      | Disables the `docker_context` module.                                             |

### Variables

| Variable | Ejemplo        | Descripción                            |
| -------- | -------------- | -------------------------------------- |
| contexto | `test_context` | El contexto actual de docker           |
| symbol   |                | Refleja el valor de la opción `symbol` |
| style\*  |                | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
