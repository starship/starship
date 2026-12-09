[Zurück zu Presets](./#catppuccin-powerline)

# Preset - Catppuccin Powerline

Dieses Preset ist eine minimal modifizierte Version von [Gruvbox Rainbow](./gruvbox-rainbow.md) unter Verwendung der Theme-Palette [Catppuccin](https://github.com/catppuccin/catppuccin).

![Screenshot für Preset Catppuccin Powerline](/presets/img/catppuccin-powerline.png)

### Voraussetzungen

- Ein [Nerd Font](https://www.nerdfonts.com/) installiert und aktiviert in Ihrem Terminal

### Konfiguration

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

[Klicken, um TOML herunterzuladen](/presets/toml/catppuccin-powerline.toml)

<<< @/public/presets/toml/catppuccin-powerline.toml
