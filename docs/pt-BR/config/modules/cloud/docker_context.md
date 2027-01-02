# Docker Context

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, and does not start with `unix://`.
The `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or `DOCKER_CONTEXT` environment variables
override the context in use. By default, `only_with_files` is `true`, so the module
is also only shown when the current directory contains a matching file.

### Opções

| Opções              | Padrão                                                                                       | Descrição                                                                         |
| ------------------- | -------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | O formato do módulo.                                                              |
| `símbolo`           | `'🐳 '`                                                                                      | O simbolo usado antes de exibir a versão do contexto docker.                      |
| `only_with_files`   | `true`                                                                                       | Exibe somente quando houver um arquivo                                            |
| `detect_extensions` | `[]`                                                                                         | Which extensions should trigger this module (needs `only_with_files` to be true). |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Which filenames should trigger this module (needs `only_with_files` to be true).  |
| `detect_folders`    | `[]`                                                                                         | Which folders should trigger this module (needs `only_with_files` to be true).    |
| `style`             | `'blue bold'`                                                                                | O estilo do módulo.                                                               |
| `disabled`          | `false`                                                                                      | Disables the `docker_context` module.                                             |

### Variáveis

| Variável | Exemplo        | Descrição                         |
| -------- | -------------- | --------------------------------- |
| context  | `test_context` | O contexto atual do docker        |
| symbol   |                | Espelha o valor da opção `symbol` |
| style\*  |                | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
