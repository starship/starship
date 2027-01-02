# Utilisation mémoire

The `memory_usage` module shows current system memory and swap usage.

Par défaut, l'utilisation du swap est affichée si le swap total du système n'est pas nul.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option      | Défaut                                    | Description                                                                    |
| ----------- | ----------------------------------------- | ------------------------------------------------------------------------------ |
| `threshold` | `75`                                      | Masquer l'utilisation de la mémoire à moins qu'elle ne dépasse ce pourcentage. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | Format du module.                                                              |
| `symbole`   | `'🐏 '`                                   | Le symbole utilisé avant d'afficher l'utilisation de la mémoire.               |
| `style`     | `'white bold dimmed'`                     | Le style pour le module.                                                       |
| `disabled`  | `true`                                    | Disables the `memory_usage` module.                                            |

### Variables

| Variable     | Exemple       | Description                                                                     |
| ------------ | ------------- | ------------------------------------------------------------------------------- |
| ram          | `31GiB/65GiB` | La mémoire système utilisée/totale .                                            |
| ram_pct      | `48%`         | Le pourcentage de la mémoire du système actuel.                                 |
| swap\*\*     | `1GiB/4GiB`   | La taille de la mémoire swap du fichier de mémoire swap du système courant.     |
| swap_pct\*\* | `77%`         | Le poucentage de la mémoire swap du fichier de mémoire swap du système courant. |
| symbole      | `🐏`          | Reflète la valeur de l'option `symbol`                                          |
| style\*      |               | Reflète la valeur de l'option `style`                                           |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
\*\*: Les informations sur le fichier SWAP est uniquement affichée si détectée sur le système courant

### Exemple

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
