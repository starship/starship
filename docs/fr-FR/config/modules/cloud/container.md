# Conteneur

The `container` module displays a symbol and container name, if inside a container.

### Options

| Option     | Défaut                           | Description                                          |
| ---------- | -------------------------------- | ---------------------------------------------------- |
| `symbole`  | `'⬢'`                            | Le symbole affiché quand vous êtes dans un conteneur |
| `style`    | `'bold red dimmed'`              | Le style pour le module.                             |
| `format`   | `'[$symbol \[$name\]]($style) '` | Format du module.                                    |
| `disabled` | `false`                          | Disables the `container` module.                     |

### Variables

| Variable | Exemple             | Description                            |
| -------- | ------------------- | -------------------------------------- |
| name     | `fedora-toolbox:35` | Le nom du conteneur                    |
| symbole  |                     | Reflète la valeur de l'option `symbol` |
| style\*  |                     | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
