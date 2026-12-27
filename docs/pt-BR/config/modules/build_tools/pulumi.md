# Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load then most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### Opções

| Opções           | Padrão                                       | Descrição                                                                 |
| ---------------- | -------------------------------------------- | ------------------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | A string de formato do módulo.                                            |
| `version_format` | `'v${raw}'`                                  | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`        | `' '`                                       | Uma string que é exibida antes do Pulumi stack.                           |
| `style`          | `'bold 5'`                                   | O estilo do módulo.                                                       |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories.            |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                             |

### Variáveis

| Variável | Exemplo    | Descrição                         |
| -------- | ---------- | --------------------------------- |
| version  | `v0.12.24` | The version of `pulumi`           |
| stack    | `dev`      | A stack Pulumi atual              |
| username | `alice`    | O nome de usuário Pulumi atual    |
| symbol   |            | Espelha o valor da opção `symbol` |
| style\*  |            | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Sem a versão do Pulumi

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```
