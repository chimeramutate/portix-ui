# portix-ui

Portix's UI kit on top of [portix-gpui](https://github.com/chimeramutate/portix-gpui): the theme (DESIGN.md tokens, light and dark), the workspace shell (top bar, icon rail, side panel) and shared components (tiles, cards, pills, tooltips, empty/error messages).

It holds no app state and does no I/O. Apps depend on this crate only and reach gpui as `portix_ui::gpui`:

```rust
use portix_ui::{self as ui, gpui};

ui::application().run(|cx| { /* open windows, render with ui::top_bar, ui::rail, ... */ });
```

Icons in `assets/icons` are [Material Design Icons](https://github.com/google/material-design-icons) (Apache-2.0).
