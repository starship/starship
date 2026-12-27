# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Options

| Option              | Défaut                                 | Description                                                                                                                                                |
| ------------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | Le nombre de dossiers auxquels le chemin d’environnement doit être tronqué. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `symbole`           | `'🅢 '`                                | Le symbole utilisé avant le nom d'environnement.                                                                                                           |
| `style`             | `'bold blue'`                          | Le style pour le module.                                                                                                                                   |
| `format`            | `'via [$symbol$environment]($style) '` | Format du module.                                                                                                                                          |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                               |

### Variables

| Variable    | Exemple      | Description                            |
| ----------- | ------------ | -------------------------------------- |
| environment | `astronauts` | L’environnement de spack courant       |
| symbole     |              | Reflète la valeur de l'option `symbol` |
| style\*     |              | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
