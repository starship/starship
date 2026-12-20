[Retornar para Predefinições](./#catppuccin-powerline)

# Predefinição Catppuccin Powerline

Esta predefinição é uma versão minimamente modificada de [Gruvbox Rainbow](./gruvbox-rainbow.md) usando a paleta do tema [Catppuccin](https://github.com/catppuccin/catppuccin).

![Captura de tela da predefinição Catppuccin Powerline](/presets/img/catppuccin-powerline.png)

### Pré-requisitos

- Uma fonte [Nerd Font](https://www.nerdfonts.com/) instalada e ativada em seu terminal

### Configuração

```sh
starship preset catppuccin-powerline -o ~/.config/starship.toml
```

By default this preset uses the Mocha flavour of Catppuccin, but you can specify any of the flavours by modifying the value of `palette`:

- `catppuccin_mocha`
- `catppuccin_frappe`
- `catppuccin_macchiato`
- `catppuccin_latte`

The [Ayu](https://github.com/ayu-theme/ayu-colors) color palette is also included, in all three of its official flavors:

- `ayu_mirage`
- `ayu_dark`
- `ayu_light`

> [!NOTE]
> [Ghostty](https://ghostty.org)'s built-in terminal theme named plain `Ayu` is the **Dark** flavor of Ayu, not Mirage. Ghostty ships `Ayu Mirage` and `Ayu Light` as separately named themes. Match `palette` to whichever one your terminal is using.

[Clique para baixar o TOML](/presets/toml/catppuccin-powerline.toml)

<<< @/public/presets/toml/catppuccin-powerline.toml
