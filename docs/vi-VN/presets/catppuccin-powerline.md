[Trở lại Mẫu thiết lập](./#catppuccin-powerline)

# Catppuccin Powerline Preset

Preset này là phiên bản được chỉnh sửa tối giản từ [Gruvbox Rainbow](./gruvbox-rainbow.md), sử dụng bảng màu của chủ đề [Catppuccin](https://github.com/catppuccin/catppuccin) .

![Ảnh chụp màn hình Catppuccin Powerline preset](/presets/img/catppuccin-powerline.png)

### Yêu cầu

- Đã cài đặt một [Nerd Font](https://www.nerdfonts.com/) và kích hoạt trong terminal của bạn

### Cấu hình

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

[Nhấp để tải TOML](/presets/toml/catppuccin-powerline.toml)

<<< @/public/presets/toml/catppuccin-powerline.toml
