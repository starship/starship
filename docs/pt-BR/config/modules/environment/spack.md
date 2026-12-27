# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Opções

| Opções              | Padrão                                 | Descrição                                                                                                                                                    |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | O número de diretórios para os quais o caminho do ambiente deve ser truncado. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `símbolo`           | `'🅢 '`                                | O simbolo usado antes do nome do environment.                                                                                                                |
| `style`             | `'bold blue'`                          | O estilo do módulo.                                                                                                                                          |
| `format`            | `'via [$symbol$environment]($style) '` | O formato do módulo.                                                                                                                                         |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                                 |

### Variáveis

| Variável    | Exemplo      | Descrição                         |
| ----------- | ------------ | --------------------------------- |
| environment | `astronauts` | O ambiente spack atual            |
| symbol      |              | Espelha o valor da opção `symbol` |
| style\*     |              | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
