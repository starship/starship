[返回全部预设](./#catppuccin-powerline)

# Catppuccin Powerline 预设

该预设是在 [Gruvbox Rainbow](./gruvbox-rainbow.md) 的基础上进行最小修改，并使用了 [Catppuccin](https://github.com/catppuccin/catppuccin) 主题配色方案。

![Catppuccin Powerline 预设截图](/presets/img/catppuccin-powerline.png)

### 前置要求

- 在你的终端中已安装并启用 [Nerd Font](https://www.nerdfonts.com/)

### 配置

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

[点击下载TOM](/presets/toml/catppuccin-powerline.toml)

<<< @/public/presets/toml/catppuccin-powerline.toml
