# GPUI 0.3.0 + GPUI Kit (gpui-component 1.0.0) API cheat sheet

Checked against the crate source on 2026-12-18. Every signature below comes from the crate
source in the cargo registry. The working example that exercises it compiles with
`cargo build`:

- Example: `<scratch>\kitprobe\src\main.rs` (cited as `probe:LINE`)
- Manifest: `...\scratchpad\kitprobe\Cargo.toml`, plus `build.rs` (turns off the PDB, see Pitfalls)

Citation prefixes (all under `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`):

| Prefix | Crate |
| --- | --- |
| `gpui/` | `gpui-0.3.0/src/` |
| `plat/` | `gpui_platform-0.3.0/src/` |
| `comp/` | `gpui-component-1.0.0/src/` |
| `base/` | `gpui-base-1.0.0/src/` (unstyled layer; gpui-component re-exports much of it) |
| `assets/` | `gpui-kit-assets-1.0.0/` |

The repo moved to `longbridge/gpui-kit`. Version 1.0.0 splits it into **gpui-base** (behavior),
**gpui-component** (styled) and **gpui-kit-assets** (icons). An umbrella crate `gpui-kit`
re-exports all of them. This doc uses the three crates directly. Story sources were read from
the `v1.0.0` git tag.

---

## 0. Cargo.toml (verified)

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = "=0.3.0"
gpui-component = "=1.0.0"
# Needed for Assets/AllAssets/icon_assets! and for the full Lucide IconName enum.
# gpui-component depends on it with default-features = false (no "bundled" feature, so no SVG data).
gpui-kit-assets = "=1.0.0"
# Only needed for RenderImage::new(Frame). gpui does not re-export `image`. gpui pins 0.25.x.
image = { version = "0.25", default-features = false }
```

gpui-component pins `gpui = "=0.3.0"` and `gpui-pre-macros = "=0.3.16"` (`comp/../Cargo.toml:302-324`).
`cargo tree -i gpui` shows a single gpui 0.3.0 in the graph.

---

## 1. App bootstrap

### 1.1 Application and assets

| API | Signature | Source |
| --- | --- | --- |
| `gpui_platform::application()` | `pub fn application() -> gpui::Application` | `plat/gpui_platform.rs:16` |
| `Application::with_assets` | `pub fn with_assets(self, asset_source: impl AssetSource) -> Self` | `gpui/app.rs:271` |
| `Application::run` | `pub fn run<F>(self, on_finish_launching: F) where F: 'static + FnOnce(&mut App)` | `gpui/app.rs:317` |
| `gpui_component::init` | `pub fn init(cx: &mut App)` initializes theme, Root plugin, input, dialogs, menus, notifications, tooltips, and calls `gpui_base::init` | `comp/lib.rs:133` |
| `gpui_kit_assets::Assets` / `AllAssets` | `AssetSource`. `Assets` holds the 101 default component icons. `AllAssets` holds all 1,830 | `assets/src/native_assets.rs:5-45` |
| `icon_assets!` | `icon_assets!($vis $Name, [IconVariant, ...])` builds a selective `AssetSource` | `assets/src/lib.rs:76` |

Compose extra icons with the default bundle. Order matters: `Assets::load` returns **Err** for
an unknown path (`assets/src/native_assets.rs:24-30`), while `icon_assets!` sources return `Ok(None)`.

```rust
// probe:43-68
gpui_kit_assets::icon_assets!(
    ExtraIcons,
    [
        House, Clock, FolderPlus, LayoutGrid, LayoutList, ZoomIn, ZoomOut, RotateCcw, Printer,
        Contrast, Guitar, FileMusic, X, Pin
    ]
);

struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        // ExtraIcons returns Ok(None) for unknown paths; Assets returns Err, so try extras first.
        if let Some(bytes) = ExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit_assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut paths = gpui_kit_assets::Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}
```

### 1.2 Opening a window. Root is mandatory.

- `App::open_window<V: 'static + Render>(&mut self, options: WindowOptions, build_root_view: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static) -> Task<anyhow::Result<WindowHandle<V>>>` (`gpui/app.rs:1768`). It opens **asynchronously**. You must `.detach()` or `.detach_and_log_err(cx)` the task. Dropping it cancels the open.
- `gpui_component::Root` is a re-export of `gpui_base::Root` (`comp/lib.rs:104`). Use `pub fn new(view: impl Into<AnyView>, window: &mut Window, cx: &mut Context<Self>) -> Self` (`base/root.rs:197`). Dialogs, sheets, notifications and tooltips are drawn by a Root *plugin* that `gpui_component::init` registers (`comp/root.rs:21-23`). There is no `render_dialog_layer` call to add any more.
- If init or Root is missing, calls panic with `"component window state is missing; call gpui_component::init before gpui_kit::open_window"` (`comp/root.rs:1038`). `gpui_kit::open_window` simply wraps the view in `base::Root::new` (gpui-kit v1.0.0 `crates/kit/src/lib.rs:195-221`).

```rust
// probe:632-679 (abridged)
gpui_platform::application()
    .with_assets(AppAssets)
    .run(|cx: &mut App| {
        gpui_component::init(cx);            // before any window
        bind_keys(cx);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.set_menus(vec![Menu::new("kitprobe").items([
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::separator(),
            MenuItem::action("Quit", Quit),
        ])]);
        Theme::update(cx, |theme| {
            theme.radius = px(6.);
            theme.radius_lg = px(10.);
            theme.font_family = "Segoe UI".into();
        });
        let bounds = Bounds::centered(None, size(px(1200.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(720.), px(480.))),
            ..TitleBar::window_options()
        };
        cx.open_window(options, |window, cx| {
            Theme::sync_system_appearance(Some(window), cx);
            apply_brand_colors(cx);
            let view = cx.new(|cx| Probe::new(window, cx));
            let handle = view.focus_handle(cx);
            window.focus(&handle, cx);
            cx.new(|cx| Root::new(view, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
```

### 1.3 Custom title bar

- `WindowOptions` fields (`gpui/platform.rs:2829-2914`): `window_bounds`, `titlebar: Option<TitlebarOptions>`, `focus`, `show`, `kind`, `is_movable`, `app_owns_titlebar_drag` (macOS only), `is_resizable`, `is_minimizable`, `display_id`, `window_background`, `app_id`, **`window_min_size: Option<Size<Pixels>>`**, `window_decorations` (X11/Wayland), `icon` (X11 only), `tabbing_identifier`, `use_display_p3`, and frame-interval limits.
- `TitlebarOptions { title: Option<SharedString>, appears_transparent: bool, traffic_light_position: Option<Point<Pixels>> }` (`gpui/platform.rs:3053`).
- `TitleBar::window_options() -> WindowOptions` sets `titlebar: Some(TitleBar::title_bar_options())` and `app_owns_titlebar_drag: true` (`comp/title_bar.rs:101`).
- `TitleBar::title_bar_options()` returns `appears_transparent: true` and `traffic_light_position: Some(point(px(9.0), px(9.0)))` (`comp/title_bar.rs:79`).
- `TitleBar::new()` (`:57`) implements `ParentElement` and `Styled`. Use `.window_controls(bool)` (`:73`) to turn off the drawn min/max/close buttons on Windows/Linux, and `.on_close_window(f)` (`:115`, Linux only). Height is `TITLE_BAR_HEIGHT = px(34.)` (`:21`). Left padding is 80px on macOS for the traffic lights and 12px elsewhere (`:22-24`).
- On Linux the story also sets `window_decorations: Some(WindowDecorations::Client)` (gpui-kit `crates/story/src/lib.rs:150`).

```rust
// probe:587-594
.child(
    TitleBar::new().child(
        h_flex()
            .gap_2()
            .child(Icon::new(Lucide::Guitar).small())
            .child("kitprobe"),
    ),
)
```

Other window controls on `Window`:

| Method | Source |
| --- | --- |
| `toggle_fullscreen(&self)` | `gpui/window.rs:7675` |
| `is_fullscreen()` | `gpui/window.rs:3587` |
| `set_window_title(&mut self, &str)` | `gpui/window.rs:3737` |
| `start_window_move()` | `gpui/window.rs:3696` |
| `zoom_window()` | `gpui/window.rs:3683` |
| `minimize_window()` | `gpui/window.rs:7670` |
| `activate_window()` | `gpui/window.rs:7660` |

### 1.4 Appearance and theme

- Read the OS setting with `App::window_appearance() -> WindowAppearance` (`gpui/app.rs:2059`) or `Window::appearance()` (`gpui/window.rs:3613`). `WindowAppearance` is `Light | VibrantLight | Dark | VibrantDark` (`gpui/platform.rs:3101`).
- Watch it with `Context<T>::observe_window_appearance(&self, window: &mut Window, callback: impl FnMut(&mut T, &mut Window, &mut Context<T>) + 'static) -> Subscription` (`gpui/app/context.rs:441`), or the window-level variant (`gpui/window.rs:2977`).
- `ThemeMode { Light, Dark }` implements `From<WindowAppearance>` (`comp/theme/mod.rs:846`, `:867`).
- Read the theme with `cx.theme()` through `ActiveTheme` on `App` (`comp/theme/mod.rs:44`). `Theme` derefs to `ThemeColor`, so `cx.theme().primary`, `.background`, `.border` and so on work.

| `Theme` API | Source |
| --- | --- |
| `Theme::change(mode: impl Into<ThemeMode>, _window: Option<&mut Window>, cx: &mut App)`. Reloads the registered ThemeConfig for that mode. | `comp/theme/mod.rs:419` |
| `Theme::sync_system_appearance(window: Option<&mut Window>, cx: &mut App)` | `:385` |
| `Theme::update<R>(cx: &mut App, edit: impl FnOnce(&mut Theme) -> R) -> R`. **The correct write path.** It keeps `tokens` and the Base projection in sync and refreshes windows. | `:308` |
| `Theme::global(cx)` / `Theme::global_mut(cx)`. With `global_mut`, call `Theme::sync_base` and `cx.refresh_windows()` yourself afterwards. | `:259` / `:271` |
| `Theme::is_dark()`, `theme_name()` | `:371`, `:376` |

`Theme` fields (`comp/theme/mod.rs:162-252`, `#[non_exhaustive]`, fields are `pub`): `colors: ThemeColor`, `tokens`,
`highlight_theme`, `light_theme: Rc<ThemeConfig>`, `dark_theme: Rc<ThemeConfig>`, `mode`, `font_family` (default `.SystemUIFont`),
`font_size` (16px), `mono_font_family`, `mono_font_size` (13px), `radius` (6), `radius_lg` (8), `window_radius` (0), `shadow`,
`focus_ring`, `transparent`, `scrollbar_mode`, `notification`, `list`, `sheet`, `motion`, `cursor_blink`.

`ThemeColor` (`comp/theme/theme_color.rs:61`) has 140 `Hsla` fields. The main ones are `background`, `foreground`,
`border`, `muted`, `muted_foreground`, `accent`, `accent_foreground`, `primary{,_hover,_active,_foreground}`,
`secondary*`, `danger*`, `warning*`, `success*`, `info*`, `ring`, `selection`, `input`, `popover`, `popover_foreground`,
`sidebar`, `sidebar_accent`, `sidebar_accent_foreground`, `sidebar_border`, `sidebar_foreground`, `sidebar_primary`,
`sidebar_primary_foreground`, `title_bar`, `title_bar_border`, `list*`, `table*`, `tab*`, `scrollbar*`, `slider_bar`,
`slider_thumb`, `switch`, `switch_thumb`, `skeleton`, `progress_bar`, `overlay`, `window_border`, `drag_border`,
`drop_target`, `link*`, `caret`, `chart_1..5`, and the base palette `red`/`green`/`blue`/`yellow`/`magenta`/`cyan` plus `_light` variants.

> **Pitfall: custom colors are lost on mode change.** `Theme::change` calls `apply_config`, which rebuilds colors from the
> registered `ThemeConfig` (`comp/theme/schema.rs:1086-1133`). It only overwrites radius and fonts when the config sets them,
> and the bundled default themes don't, so those survive. Re-apply custom colors after every `change`, or register your own
> theme JSON with `ThemeRegistry::global_mut(cx).load_themes_from_str(..)` (`comp/theme/registry.rs:178`) or with `watch_dir` (`:112`).
> You can also set `theme.light_theme` / `dark_theme` directly.

```rust
// probe:147-152 (inside Probe::new)
cx.observe_window_appearance(window, |this, window, cx| {
    let mode: ThemeMode = window.appearance().into();
    this.dark = mode.is_dark();
    Theme::change(mode, Some(window), cx);
    apply_brand_colors(cx); // Theme::change reloads the registered palette
}),

// probe:618-623
fn apply_brand_colors(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.colors.primary = gpui::hsla(32. / 360., 0.9, 0.5, 1.);
        theme.colors.primary_hover = gpui::hsla(32. / 360., 0.9, 0.45, 1.);
    });
}
```

---

## 2. Components

Common traits:

| Trait or helper | Provides | Source |
| --- | --- | --- |
| `Sizable` | `.with_size()`, `.xsmall()`, `.small()`, `.large()`. `Size` is `XSmall | Small | Medium | Large | Size(Pixels)` | `comp/sizing.rs:190` |
| `Disableable`, `Selectable`, `Collapsible` | | `base/component_traits.rs:12,39,53` |
| `h_flex()`, `v_flex()` | Plain functions returning `Div` | `base/styled.rs:39,48`, re-exported in `comp/styled.rs:8` |

### 2.1 Sidebar (`gpui_component::sidebar`)

| API | Signature | Source |
| --- | --- | --- |
| `Sidebar<E: SidebarItem>::new` | `new(id: impl Into<ElementId>)` | `comp/sidebar/mod.rs:256` |
| `Sidebar` builders | `.side(Side)`, `.collapsible(impl Into<SidebarCollapsible>)` (`bool`: true→Icon, false→None), `.collapsed(bool)`, `.header(impl IntoElement)`, `.footer(impl IntoElement)`, `.child(E)`, `.children(iter)`. Also `Styled` (`.w(px(220.))`). | `:272-317` |
| `SidebarCollapsible` | `Icon` (default, collapses to icon width), `Offcanvas`, `None` | `:56` |
| `SidebarGroup<E>` | `new(label)`, `.child(E)`, `.children(iter)`, `.suffix(Fn(&mut Window,&mut App)->impl IntoElement)` | `comp/sidebar/group.rs:22-56` |
| `SidebarMenu` | `new()`, `.child(impl Into<SidebarMenuItem>)`, `.children(iter)` | `comp/sidebar/menu.rs:296-323` |
| `SidebarMenuItem` | `new(label)`, `.id()`, `.icon(impl Into<Icon>)`, `.active(bool)`, `.on_click(Fn(&ClickEvent,&mut Window,&mut App))`, `.default_open(bool)`, `.click_to_open(bool)`, `.click_to_toggle(bool)`, `.children(iter)` (submenu), `.suffix(..)`, `.disable(bool)`, `.context_menu(Fn(PopupMenu,&mut Window,&mut App)->PopupMenu)` | `:476-624` |
| `SidebarHeader` / `SidebarFooter` | `new()`. `ParentElement`, `Styled`, and also `DropdownMenu` | `comp/sidebar/header.rs:22`, `footer.rs:19` |
| `SidebarToggleButton` | `new()`, `.side()`, `.collapsed(bool)`, `.on_click(..)` | `comp/sidebar/mod.rs:329-362` |

The sidebar does not store its own collapsed state. Keep the flag in your view and pass it to `.collapsed()`.

```rust
// probe:255-296 (abridged)
Sidebar::new("sidebar")
    .collapsible(true)
    .collapsed(self.sidebar_collapsed)
    .w(px(220.))
    .child(
        SidebarGroup::new("Library").child(SidebarMenu::new().children(
            items.into_iter().enumerate().map(|(ix, (icon, label))| {
                SidebarMenuItem::new(label)
                    .icon(icon)
                    .active(self.active_item == ix)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_item = ix;
                        cx.notify();
                    }))
            }),
        )),
    )
    .child(SidebarGroup::new("Folders").child(SidebarMenu::new().child(
        SidebarMenuItem::new("Scores")
            .icon(Lucide::Folder)
            .default_open(true)
            .children([
                SidebarMenuItem::new("Bach").icon(Lucide::FileMusic),
                SidebarMenuItem::new("Sor").icon(Lucide::FileMusic),
            ])
            .context_menu(|menu, _, _| {
                menu.menu("Reveal in Explorer", Box::new(Reveal))
                    .separator()
                    .item(PopupMenuItem::new("Pin").on_click(|_, _, _| {}))
            }),
    )))
```

### 2.2 Breadcrumb (`gpui_component::breadcrumb`)

- `Breadcrumb::new()`, `.id()`, `.child(impl Into<BreadcrumbItem>)`, `.children(iter)` (`comp/breadcrumb.rs:128-155`). `&str` and `SharedString` convert into an item.
- `BreadcrumbItem::new(label)`, `.disabled(bool)`, `.on_click(Fn(&ClickEvent,&mut Window,&mut App))` (`:33-49`). The last item is styled as current automatically.

```rust
// probe:329-337
Breadcrumb::new()
    .child(BreadcrumbItem::new("Library").on_click(cx.listener(|this, _, _, cx| {
        this.active_item = 0;
        cx.notify();
    })))
    .child("Scores")
    .child(BreadcrumbItem::new("Bach")),
```

### 2.3 Button (`gpui_component::button`)

| API | Signature | Source |
| --- | --- | --- |
| `Button::new` | `new(id: impl Into<ElementId>)` | `comp/button/button.rs:261` |
| `.label` | `.label(impl Into<SharedString>)` | `:396` |
| `.icon` | `.icon(impl Into<ButtonIcon>)`. With no label this gives an **icon-only button**. Accepts both `IconName` enums, `Icon`, `Spinner` or `ProgressCircle`. | `:422`, `button_icon.rs:14-79` |
| Tooltips | `.tooltip(impl Into<SharedString>)`, `.tooltip_with_action(text, &dyn Action, Option<&str> /*key context*/)` (shows the keybinding), `.tooltip_placement(Placement)`, `.tooltip_show_delay(Duration)` | `:428-451` |
| Other | `.loading(bool)`, `.compact()`, `.outline()`, `.rounded(..)`, `.toggled(bool)`, `.on_click(Fn(&ClickEvent,&mut Window,&mut App))`, `.on_hover(Fn(&bool,..))`, `.track_focus(&FocusHandle)`, `.tab_stop(bool)` | `:357-574` |
| `ButtonVariants` (import the trait) | `.primary() .secondary() .danger() .warning() .success() .info() .ghost() .link() .text() .custom(ButtonCustomVariant)` | `:51-103` |
| Other traits | `Sizable` (`.small()`), `Disableable` (`.disabled(bool)`), `Selectable` | `:601-650` |

```rust
// probe:314-322
Button::new("back")
    .ghost()
    .small()
    .icon(IconName::ArrowLeft) // legacy enum also works
    .tooltip_with_action("Back", &GoBack, Some(CONTEXT))
    .on_click(cx.listener(|this, _, window, cx| this.go_back(&GoBack, window, cx))),
```

### 2.4 Icon and IconName: two enums

- **`gpui_component::IconName`** is the legacy, `#[non_exhaustive]`, 101-variant enum. All of its SVGs are in `Assets` (`comp/icon.rs:16-41`).
- **`gpui_kit_assets::IconName`** is the full catalog: 1,818 Lucide 1.43.0 icons plus 12 GPUI Kit icons, generated at build time and listed in `IconName::ALL`. Only the 101 names in `assets/default-icons.txt` are embedded by `Assets`. The rest need `AllAssets` (+~1 MiB) or `icon_assets!` (`assets/README.md`).
- Both implement `IconNamed`. `Icon: From<T: IconNamed>` (`comp/icon.rs:63`), so `.icon(..)`, `Icon::new(..)` and `.child(name)` accept either enum. The legacy enum converts with `.into()`.
- `Icon::new(impl Into<Icon>)` (`:167`), `.path(..)` (`:179`), `.data(&[u8])` (`:198`), `.rotate(radians)` (`:237`), `.transform(..)`, `Sizable`, `Styled` (`.size_4()`, `.text_color()`). You can override paths with `set_icon_resolver` (`:96`).
- Variant names are Lucide kebab-case converted to PascalCase.

Requested names, checked against the generated enum and `default-icons.txt`:

| Lucide name | `gpui_kit_assets::IconName` | In legacy `gpui_component::IconName` and the default `Assets`? |
| --- | --- | --- |
| arrow-left / arrow-right / arrow-up | `ArrowLeft` / `ArrowRight` / `ArrowUp` | yes |
| house | `House` | **no** (no `Home` variant) |
| clock | `Clock` | **no** |
| star | `Star` (also `StarFill`, `StarOff` in legacy) | yes |
| folder / folder-open | `Folder` / `FolderOpen` (legacy also has `FolderClosed`) | yes |
| folder-plus | `FolderPlus` | **no** |
| search | `Search` | yes |
| layout-grid / layout-list | `LayoutGrid` / `LayoutList` | **no** |
| panel-left / panel-right | `PanelLeft` / `PanelRight` (+ `PanelLeftOpen/Close`, `PanelRightOpen/Close`) | yes |
| info | `Info` | yes |
| zoom-in / zoom-out | `ZoomIn` / `ZoomOut` | **no** |
| rotate-ccw / rotate-cw | `RotateCcw` / `RotateCw` | ccw **no**, cw yes |
| chevron-left / chevron-right | `ChevronLeft` / `ChevronRight` | yes |
| printer | `Printer` | **no** |
| contrast | `Contrast` | **no** |
| maximize / minimize | `Maximize` / `Minimize` | yes |
| settings | `Settings` (+ `Settings2`) | yes |
| guitar | `Guitar` | **no** |
| file-music | `FileMusic` | **no** |
| x | `X` | **no**. Legacy has `Close` (custom `icons/close.svg`) and `WindowClose` |
| loader | `Loader` (+ `LoaderCircle`) | yes |
| triangle-alert | `TriangleAlert` | yes |
| sun / moon | `Sun` / `Moon` | yes |
| ellipsis | `Ellipsis` (+ `EllipsisVertical`) | yes |
| refresh-cw | `RefreshCw` | yes |
| pin | `Pin` | **no** |

The "no" names need the `ExtraIcons` composition in section 1.1. Without it they draw nothing: the asset load fails and gets logged.

### 2.5 Input (`gpui_component::input`)

- Create state: `cx.new(|cx| InputState::new(window, cx).placeholder("Search…"))`. `InputState = InputBaseState<InputMode>` (`base/input/input/mod.rs:10`).
- `InputState::new(window: &mut Window, cx: &mut Context<Self>) -> Self` (`base/input/base/state.rs:15824`)
- `.placeholder(..)` (`:1214`), `.default_value(..)` (`:1780`)
- `set_value(&mut self, value: impl Into<InputContent>, window, cx)` (`:1413`), `value(&self) -> SharedString` (`:1796`), `focus(&self, window, cx)` (`:1879`)
- `InputEvent { Change, PressEnter { secondary: bool, shift: bool }, Focus, Blur }` (`base/input/base/state.rs:147`)
- Element: `Input::new(&Entity<InputState>)` (`comp/input/input.rs:330`), with `.prefix(el)` (`:423`), `.suffix(el)` (`:428`), `.cleanable(bool)` (`:464`), `.appearance(bool)`, `.bordered(bool)`, `.disabled(bool)`, `.readonly(bool)`, and `Sizable`.

```rust
// probe:129-139
cx.subscribe_in(&search, window, |this, state, event: &InputEvent, _window, cx| {
    match event {
        InputEvent::Change => {
            this.query = state.read(cx).value();
            cx.notify();
        }
        InputEvent::PressEnter { .. } => {}
        _ => {}
    }
}),
// probe:340-345
Input::new(&self.search)
    .small()
    .cleanable(true)
    .prefix(Icon::new(Lucide::Search).small()),
```

### 2.6 Slider (`gpui_component::slider`)

- `SliderState::new()` builder: `.min(f32) .max(f32) .step(f32) .default_value(impl Into<SliderValue>) .scale(SliderScale) .mapping(..)` (`base/slider.rs:191-295`)
- `set_value(&mut self, impl Into<SliderValue>, &mut Window, &mut Context<Self>)` (`:302`), `value() -> SliderValue` (`:347`)
- `SliderValue { Single(f32), Range(f32, f32) }` has `.start()` and `.end()` (`:35`, `:97`)
- `SliderEvent { Change(SliderValue), Release(SliderValue) }` (`:20`)
- `Slider::new(&Entity<SliderState>)` with `.horizontal() .vertical() .disabled(bool) .reverse()` (`comp/slider.rs:115-173`)

```rust
// probe:119-126, 140-145
let slider = cx.new(|_| SliderState::new().min(64.).max(512.).step(1.).default_value(160.));
cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
    if let SliderEvent::Change(value) = event {
        this.zoom = value.start() / 160.;
        cx.notify();
    }
}),
```

### 2.7 Resizable panels

- `h_resizable(id) -> ResizablePanelGroup` and `v_resizable(id)` (`comp/resizable.rs:29,34`). Both add the styled handle.
- `resizable_panel() -> ResizablePanel` (`base/resizable/mod.rs:27`).
- `ResizablePanelGroup` (`base/resizable/panel.rs:28`): `.child(impl Into<ResizablePanel>)` (any `Into<AnyElement>` works, as does a nested group), `.children(..)`, `.with_state(&Entity<ResizableState>)` (`:64`), `.on_resize(Fn(&Entity<ResizableState>, &mut Window, &mut App))` (`:108`), `.size(Pixels)`.
- `ResizablePanel`: `.size(impl Into<Pixels>)` (initial), `.size_range(impl Into<Range<Pixels>>)`, `.visible(bool)`, `.fixed()` (keeps its size when the container resizes), `ParentElement`, `Styled` (`:277-303`). Its docs warn against `.absolute()` and `.overflow_hidden()` on panels (`:236-242`).
- To persist sizes, read `ResizableState::sizes() -> &Vec<Pixels>` (`base/resizable/mod.rs:56`).
- Standalone edge handle: `resize_handle::<T, E>(id, Axis)` (`comp/resizable.rs:42`).

```rust
// probe:601-610
h_resizable("main-split")
    .child(resizable_panel().child(self.render_grid(cx)))
    .child(
        resizable_panel()
            .size(px(280.))
            .size_range(px(200.)..px(480.))
            .child(self.render_inspector(cx)),
    ),
```

### 2.8 Virtualized lists

**`v_virtual_list`** (gpui-base, re-exported at `gpui_component::v_virtual_list`). Items can have different sizes:

```rust
pub fn v_virtual_list<R, V>(view: Entity<V>, id: impl Into<ElementId>, item_sizes: Rc<Vec<Size<Pixels>>>,
    f: impl 'static + Fn(&mut V, Range<usize>, &mut Window, &mut Context<V>) -> Vec<R>) -> VirtualList
where R: IntoElement, V: Render                                   // base/virtual_list.rs:156
```

- `h_virtual_list` is at `:180`. `.track_scroll(&VirtualListScrollHandle)` is at `:260`.
- `VirtualListScrollHandle::new()`, `.scroll_to_item(ix, ScrollStrategy)`, `.scroll_to_bottom()`, `.base_handle() -> &ScrollHandle` (`:97-136`). It derefs to `ScrollHandle`.
- For a thumbnail grid, make each *row* one item: the closure returns an `h_flex` of N tiles. Keep `item_sizes` in an `Rc` field and rebuild it only when the row count or row height changes.

**`uniform_list`** (gpui core). Every row has the same height. In 0.3.0 the closure has **no view param**, so wrap it with `cx.processor`:

```rust
pub fn uniform_list<R>(id: impl Into<ElementId>, item_count: usize,
    f: impl 'static + Fn(Range<usize>, &mut Window, &mut App) -> Vec<R>) -> UniformList   // gpui/elements/uniform_list.rs:22
```

Use `.track_scroll(&UniformListScrollHandle)` (`:679`). `UniformListScrollHandle::scroll_to_item(ix, ScrollStrategy)` is at `:150`.

```rust
// probe:389-414 (v_virtual_list) and 525-533 (uniform_list)
v_virtual_list(cx.entity(), "rows", self.row_sizes.clone(),
    move |this: &mut Probe, range: Range<usize>, _window, cx| {
        range.map(|ix| h_flex().id(ix).gap_2().h(px(180.)).children((0..4).map(|col| {
            div().size(tile).rounded(cx.theme().radius).bg(cx.theme().muted)
                .child(format!("{} / {}", this.rows[ix], col))
        }))).collect()
    },
)
.track_scroll(&self.vlist_scroll),

uniform_list("recent", 50, cx.processor(|this: &mut Probe, range: Range<usize>, _window, _cx| {
    range.map(|ix| div().id(ix).child(this.rows[ix].clone())).collect::<Vec<_>>()
}))
.h(px(120.)),
```

### 2.9 Scrollbar

- `Scrollbar::vertical<H: ScrollbarHandle + Clone>(&H)`, `::horizontal`, `::new` (both axes) (`base/scrollbar.rs:881-907`).
- `ScrollbarHandle` is implemented for `ScrollHandle`, `UniformListScrollHandle` and `ListState` (`:84,102,121`). It is **not** implemented for `VirtualListScrollHandle`, so pass `.base_handle()`.
- Builders: `.id()`, `.mode(ScrollbarMode)`, `.axis(..)`, `.placement(..)`, `.styles(..)` (`:914-1004`).
- On any div, the `ScrollableElement` trait gives `.overflow_scrollbar()`, `.overflow_x_scrollbar()` and `.overflow_y_scrollbar()` (`comp/scroll/scrollable.rs:16,48-62`).
- Global display mode is `theme.scrollbar_mode` / `Theme::set_scrollbar_mode` (`comp/theme/mod.rs:407`), and follows the OS by default.

```rust
// probe:420-428
.child(div().absolute().top_0().right_0().bottom_0().w(px(16.))
    .child(Scrollbar::vertical(self.vlist_scroll.base_handle())))
```

### 2.10 Tooltip

- On components, use `.tooltip("text")` where it is offered (Button, Switch, Checkbox).
- On any stateful element, use gpui's `StatefulInteractiveElement::tooltip(Fn(&mut Window,&mut App)->AnyView)` (`gpui/elements/div.rs:1728`) with `Tooltip::new(text).build(window, cx)` (`comp/tooltip.rs:49,87`). `Tooltip` also has `.action(&dyn Action, Option<&str>)` and `.key_binding(Option<Kbd>)`.

```rust
// probe:505-509
div().id("hint").child("hover me")
    .tooltip(|window, cx| Tooltip::new("A tooltip").build(window, cx)),
```

### 2.11 Popover, context menu and dropdown menu

| API | Signature | Source |
| --- | --- | --- |
| `Popover::new` | `new(id)` | `comp/popover.rs:140` |
| `.trigger` | `.trigger<T: Selectable + IntoElement + 'static>(T)`. `Button` qualifies. | `:203` |
| `.content` | `.content(Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E)`. Runs on every render. | `:267` |
| Other builders | `.anchor(..)`, `.default_open(bool)`, `.open(bool)` + `.on_open_change(Fn(&bool,..))` (controlled), `.overlay_closable(bool)`, `.appearance(bool)`, `.mouse_button(MouseButton)` | `:167-293` |
| `ContextMenuExt::context_menu` | `fn context_menu(self, f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static) -> ContextMenu<Self>`. Applies to any `InteractiveElement + ParentElement + Styled`. Shift+F10 opens it from the keyboard. | `comp/menu/context_menu.rs:60-69` |
| `DropdownMenu::dropdown_menu(f)` / `dropdown_menu_with_anchor(anchor, f)` | Available on Button, SidebarHeader/Footer, and anything that is `Styled + Selectable + InteractiveElement` | `comp/menu/dropdown_menu.rs:12` |
| `PopupMenu` builders | `.menu(label, Box<dyn Action>)`, `.menu_with_icon(label, icon, action)`, `.menu_with_check(label, bool, action)`, `.link(label, href)`, `.separator()`, `.submenu(..)`, `.label(..)`, `.item(impl Into<PopupMenuItem>)` | `comp/menu/popup_menu.rs:556-824` |
| `PopupMenuItem` | `new(label)`, `.icon()`, `.on_click(Fn(&ClickEvent,&mut Window,&mut App))`, `.disabled()`, `.checked()`, `.danger()`, `PopupMenuItem::separator()` | `:89-264` |

```rust
// probe:358-367, 369-380, 430-434
Popover::new("info-popover")
    .trigger(Button::new("info").ghost().icon(Lucide::Info))
    .content(|_, _, _| v_flex().gap_2().child(Label::new("Details"))
        .child(Kbd::new(Keystroke::parse("ctrl-o").unwrap()))
        .child(Kbd::label("Alt+←"))),

Button::new("more").ghost().icon(Lucide::Ellipsis)
    .dropdown_menu(|menu, _, _| {
        menu.menu_with_icon("Print…", Lucide::Printer, Box::new(Reveal))
            .item(PopupMenuItem::new("Website").on_click(|_, _, cx| cx.open_url("https://gpui-kit.com")))
    }),

div() /* ... */ .context_menu(|menu, _, _| {
    menu.menu_with_icon("Reveal in Explorer", Lucide::FolderOpen, Box::new(Reveal))
        .separator()
        .menu("Zoom in", Box::new(ZoomIn))
})
```

### 2.12 Dialog and Notification: `WindowExt` on `Window`

Import `gpui_component::WindowExt as _` (`comp/window_ext.rs:13`).

- `fn open_dialog<F>(&mut self, cx: &mut App, build: F) -> DialogId where F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static` (`:75`). The builder **re-runs** whenever the layer rebuilds. Create entities such as `InputState` before opening, never inside the builder.
- Also `open_alert_dialog` (`:101`), `close_dialog` (`:112`), `close_dialog_by_id`, `close_all_dialogs`, and `open_sheet` / `open_sheet_at(Placement, ..)` (`:20-38`).
- `Dialog` (`comp/dialog/dialog.rs:336`) implements `ParentElement` and `Styled`. Builders: `.title(el)` (`:448`), `.footer(el)` (`:468`), `.on_ok(Fn(&ClickEvent,&mut Window,&mut App)->bool)` (return `true` to close, `:509`), `.on_cancel(..)->bool` (`:520`), `.on_close(..)` (`:498`), `.close_button(bool)`, `.width(px)`, `.overlay_closable(bool)`, `.keyboard(bool)`, `.button_props(DialogButtonProps)` (with `ok_text`, `cancel_text`, `show_cancel`, `:61-104`).
- `fn push_notification(&mut self, note: impl Into<Notification>, cx: &mut App)` (`comp/window_ext.rs:123`). Also `remove_notification::<T>()` and `clear_notifications()`.
- `Notification` (`comp/notification.rs:114`): `new()`, `::info/success/warning/error(msg)` (`:203-224`), `.title()`, `.message()`, `.icon()`, `.id::<T>()` (dedupe key), `.autohide(bool)`, `.on_click(..)`, `.action(..)`, `.placement(Anchor)`, `.system()` (OS toast) (`:174-347`).

```rust
// probe:485-503
window.open_dialog(cx, |dialog, _, _| {
    dialog.title("About kitprobe").child("gpui 0.3.0 + gpui-component 1.0.0").on_ok(|_, _, _| true)
});
// ...
window.push_notification(Notification::success("Thumbnail queued"), cx);
```

### 2.13 Small components

| Component | API | Source |
| --- | --- | --- |
| `Kbd` | `Kbd::new(Keystroke)` (note `Keystroke::parse(&'static str)`, `gpui/platform/keystroke.rs:120`), `Kbd::label(text)`, `Kbd::binding_for_action(..)`, `.outline()` | `comp/kbd.rs:29-107` |
| `Switch` | `new(id)`, `.checked(bool)`, `.label(..)`, `.on_click(Fn(&bool,&mut Window,&mut App))` (alias of `on_change`; it is **controlled**, so store the value and `notify`), `.tooltip(..)` | `comp/switch.rs:37-121` |
| `Checkbox` | `new(id)`, `.checked(bool)`, `.indeterminate(bool)`, `.label(..)`, `.on_click(Fn(&bool,..))` | `comp/checkbox.rs:46-131` |
| `TabBar` | `new(id)`, `.underline()`, `.pill()`, `.outline()`, `.segmented()`, `.selected_index(usize)`, `.on_click(Fn(&usize,&mut Window,&mut App))`, `.child(impl Into<Tab>)`, `.prefix()`, `.suffix()` | `comp/tab/tab_bar.rs:72-207` |
| `Tab` | `Tab::new().label(..).icon(..)`. `From<&str>` and `From<IconName>` are also implemented. | `comp/tab/tab.rs:570-650` |
| Divider = `Separator` | `Separator::vertical()`, `::horizontal()`, `*_dashed()`, `.label(..)`, `.color(..)` | `comp/separator.rs:28-74` |
| `Skeleton` | `Skeleton::new().secondary()`, plus `Styled` for size | `comp/skeleton.rs:17-25` |
| `Spinner` | `Spinner::new()`, `.icon()`, `.color(Hsla)`, `.ease(..)`, `Sizable` | `comp/spinner.rs:20-47` |
| `Label` | `Label::new(text)` | `comp/label.rs:76` |

---

## 3. Core gpui 0.3.0

### 3.1 Entities, Render and listeners

- `impl Render for V { fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement }`.
- `cx.new(|cx| ...)` creates an `Entity<T>`.
- `Context::listener(&self, Fn(&mut T, &E, &mut Window, &mut Context<T>)) -> impl Fn(&E, &mut Window, &mut App)` (`gpui/app/context.rs:241`)
- `Context::processor(&self, Fn(&mut T, E, &mut Window, &mut Context<T>) -> R) -> impl Fn(E, &mut Window, &mut App) -> R` (`:255`)
- `Context::subscribe` (`:93`) and `subscribe_in(&Entity<E>, &mut Window, Fn(&mut T, &Entity<E>, &Evt, &mut Window, &mut Context<T>))` (`:336`)
- `cx.stop_propagation()` (`gpui/app.rs:3034`) and `cx.notify()`

### 3.2 Actions, key bindings and focus

| API | Source |
| --- | --- |
| `actions!(namespace, [A, B, ...])` creates unit-struct actions | `gpui/action.rs:24` |
| `KeyBinding::new<A: Action>(keystrokes: &'static str, action: A, context: Option<&str>)` | `gpui/keymap/binding.rs:35` |
| `App::bind_keys(impl IntoIterator<Item = KeyBinding>)` | `gpui/app.rs:2995` |
| Global handler: `App::on_action<A: Action>(&mut self, Fn(&A, &mut App))` | `gpui/app.rs:3014` |
| Element: `.key_context(..)` | `gpui/elements/div.rs:853` |
| Element: `.track_focus(&FocusHandle)` | `gpui/elements/div.rs:811` |
| Element: `.on_action(Fn(&A, &mut Window, &mut App))` | `gpui/elements/div.rs:1152` |
| `cx.focus_handle()` | |
| `Window::focus(&mut self, &FocusHandle, &mut App)` | `gpui/window.rs:3061` |
| `FocusHandle::focus(&self, &mut Window, &mut App)` | `gpui/window.rs:616` |
| `impl Focusable for V { fn focus_handle(&self, _: &App) -> FocusHandle }` | |

Key-context bindings only fire while focus is inside the element that has that context, so focus the view after opening it (probe:669-670).

```rust
// probe:74-90
actions!(kitprobe, [GoBack, GoForward, ZoomIn, ZoomOut, ToggleFullscreen, OpenFolder, Quit, Reveal]);
const CONTEXT: &str = "Probe";
fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-left", GoBack, Some(CONTEXT)),
        KeyBinding::new("ctrl-=", ZoomIn, Some(CONTEXT)),
        KeyBinding::new("f11", ToggleFullscreen, Some(CONTEXT)),
        KeyBinding::new("ctrl-q", Quit, None),
        // ...
    ]);
}
// probe:551-561
v_flex().id("probe").key_context(CONTEXT).track_focus(&self.focus_handle)
    .on_action(cx.listener(Self::go_back))   // fn go_back(&mut self, _: &GoBack, _: &mut Window, cx: &mut Context<Self>)
```

### 3.3 Mouse navigation buttons, wheel zoom and pinch

| API | Signature | Source |
| --- | --- | --- |
| `MouseButton` | `{ Left, Right, Middle, Navigate(NavigationDirection) }` | `gpui/interactive.rs:453` |
| `NavigationDirection` | `{ Back, Forward }` | `gpui/interactive.rs:483` |
| `.on_mouse_down` | `.on_mouse_down(button: MouseButton, Fn(&MouseDownEvent, &mut Window, &mut App))` | `gpui/elements/div.rs:892` |
| `.on_scroll` | `.on_scroll(Fn(&ScrollEvent, &mut Window, &mut App))` | `gpui/elements/div.rs:1083` |
| `ScrollEvent` | `{ position, delta: ScrollDelta, modifiers: Modifiers, touch_phase, source }` | `gpui/interactive.rs:522` |
| `ScrollDelta::pixel_delta(line_height)` | | `gpui/interactive.rs:635` |
| `Modifiers` | `{ control, alt, shift, platform, function }`. `.secondary(cx)` means cmd on macOS and ctrl elsewhere. | `gpui/platform/keystroke.rs:492,527` |
| `.on_pinch` | **Exists.** `.on_pinch(Fn(&PinchEvent, &mut Window, &mut App))` and `.capture_pinch` | `gpui/elements/div.rs:1104,1127` |
| `PinchEvent` | `{ position, delta: f32 /* +0.1 = +10% */, modifiers, phase: TouchPhase }` | `gpui/interactive.rs:592` |

- `on_scroll_wheel` / `ScrollWheelEvent` still exist but are **`#[deprecated]`** aliases of `on_scroll` / `ScrollEvent` (`gpui/elements/div.rs:1090-1092`, `gpui/interactive.rs:540-542`).
- Pinch platform support: macOS trackpad (`gpui_platform_macos-0.3.0/src/events.rs:259`) and Windows precision touchpads through DirectManipulation (`gpui_platform_windows-0.3.0/src/direct_manipulation.rs:184`). Touchscreen pinch recognition is "not implemented yet" (`gpui/gestures.rs:527`).

```rust
// probe:563-586
.on_mouse_down(
    MouseButton::Navigate(NavigationDirection::Back),
    cx.listener(|this, _: &MouseDownEvent, window, cx| this.go_back(&GoBack, window, cx)),
)
.on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
    if event.modifiers.control {
        let dy = event.delta.pixel_delta(window.line_height()).y;
        this.zoom = (this.zoom * if dy > px(0.) { 1.1 } else { 1. / 1.1 }).clamp(0.25, 4.);
        cx.stop_propagation();
        cx.notify();
    }
}))
.on_pinch(cx.listener(|this, event: &PinchEvent, _, cx| {
    this.zoom = (this.zoom * (1.0 + event.delta)).clamp(0.25, 4.);
    cx.notify();
}))
```

### 3.4 Images from a BGRA buffer

| API | Source |
| --- | --- |
| `pub struct RenderImage` ("A cached and processed image, in **BGRA** format") | `gpui/assets.rs:43` |
| `RenderImage::new(data: impl Into<SmallVec<[image::Frame; 1]>>)`. A `Vec<Frame>` works. | `gpui/assets.rs:61` |
| `img(source: impl Into<ImageSource>) -> Img`, with `impl From<Arc<RenderImage>> for ImageSource` | `gpui/elements/img.rs:212`, `:118` |
| `App::drop_image(&mut self, image: Arc<RenderImage>, current_window: Option<&mut Window>)` frees the GPU atlas entry in every window. Call it when you replace a thumbnail. | `gpui/app.rs:3495` |
| `Window::drop_image` | `gpui/window.rs:6055` |

```rust
// probe:227-252
if let Some(old) = self.thumb.take() { cx.drop_image(old, Some(window)); }
let work = cx.background_executor().spawn(async move {
    let (w, h) = (64u32, 64u32);
    let mut bgra = vec![0u8; (w * h * 4) as usize];   // bytes in B,G,R,A order
    /* fill */
    let buffer = image::RgbaImage::from_raw(w, h, bgra).expect("buffer size");
    Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
});
cx.spawn(async move |this, cx| {
    let image = work.await;
    this.update(cx, |this, cx| { this.thumb = Some(image); cx.notify(); }).ok();
}).detach();
// render: img(image.clone()).size(px(64.))
```

### 3.5 Async work

| API | Source |
| --- | --- |
| `Context<T>::spawn<AsyncFn, R>(&self, f: AsyncFn) -> Task<R> where AsyncFn: AsyncFnOnce(WeakEntity<T>, &mut AsyncApp) -> R + 'static` | `gpui/app/context.rs:225` |
| `Context::spawn_in(&self, &Window, ..)` | `gpui/app/context.rs:649` |
| `App::spawn` | `gpui/app.rs:2712` |
| `App::background_executor(&self) -> &BackgroundExecutor` | `gpui/app.rs:2644` |
| `BackgroundExecutor::spawn<R: Send + 'static>(&self, impl Future<Output = R> + Send + 'static) -> Task<R>` | `gpui/executor.rs:120` |
| `Task::detach()` | `gpui_scheduler-0.3.0/src/executor.rs:610` |
| `.detach_and_log_err(cx)` from `TaskExt`, which is in `gpui::prelude` | `gpui/executor.rs:57`, `gpui/prelude.rs` |

- There is **no** `cx.background_spawn` on `App` or `Context` in 0.3.0. Use `cx.background_executor().spawn(..)`.
- A dropped `Task` is cancelled. Store it or `.detach()` it.

### 3.6 Platform services

| API | Signature | Source |
| --- | --- | --- |
| `prompt_for_paths` | `App::prompt_for_paths(&self, options: PathPromptOptions) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>>` (futures oneshot) | `gpui/app.rs:2289` |
| `PathPromptOptions` | `{ files: bool, directories: bool, multiple: bool, prompt: Option<SharedString> }` | `gpui/platform.rs:3163` |
| `prompt_for_new_path(&self, directory: &Path, suggested_name: Option<&str>)` | | `gpui/app.rs:2302` |
| `open_url(&self, url: &str)` | | `gpui/app.rs:2199` |
| `reveal_path(&self, path: &Path)` | Shows the path in Explorer or Finder | `gpui/app.rs:2311` |
| `open_with_system(&self, path: &Path)` | | `gpui/app.rs:2316` |
| `set_menus(&self, menus: impl IntoIterator<Item = Menu>)` | | `gpui/app.rs:3164` |
| `Menu::new(name).items([...])` | | `gpui/platform/app_menu.rs:17,26` |
| `MenuItem::action(name, action)`, `::separator()`, `::submenu(Menu)` | | `gpui/platform/app_menu.rs:126,108,113` |
| `quit(&self)` | | `gpui/app.rs:1456` |
| `activate(ignoring_other_apps: bool)` | | `gpui/app.rs:1830` |
| `set_app_identity(identifier, name)` | Windows AppUserModelID. Needed for system notifications. | `gpui/app.rs:2219` |

`prompt_for_paths` returns a nested result: `Ok(Ok(Some(paths)))`.

```rust
// probe:206-224
let rx = cx.prompt_for_paths(PathPromptOptions {
    files: false, directories: true, multiple: false, prompt: Some("Choose folder".into()),
});
cx.spawn(async move |this, cx| {
    if let Ok(Ok(Some(mut paths))) = rx.await {
        let path = paths.remove(0);
        this.update(cx, |this, cx| { this.folder = Some(path); cx.notify(); }).ok();
    }
}).detach();
```

### 3.7 Fonts

- `TextSystem::add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()>` (`gpui/text_system.rs:304`), called as `cx.text_system().add_fonts(...)` (`gpui/app.rs:2755`). After that, refer to the font by family name: `theme.font_family = "Inter".into()` or `.font_family("Inter")`.
- Font features: `Styled::font_features(FontFeatures)` (`gpui/styled.rs:714`). `pub struct FontFeatures(pub Arc<Vec<(String, u32)>>)` (`gpui/text_system/font_features.rs:8`) has a public tuple field, so tabular numbers are `FontFeatures(Arc::new(vec![("tnum".into(), 1)]))`. The only named constructor is `disable_ligatures()`.

```rust
// probe:474-478, 625-630
div().font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
     .child(format!("zoom {:>5.1}%", self.zoom * 100.)),
cx.text_system().add_fonts(vec![Cow::Owned(bytes)]).expect("font");
```

### 3.8 Animation and reduced motion

- `Animation::new(Duration)` (`gpui/elements/animation.rs:36`), `.repeat()` (`:48`), `.with_easing(Fn(f32)->f32)` (`:64`), `.with_max_fps(..)`, `.with_steps(..)`.
- `AnimationExt::with_animation(self, id, Animation, animator: Fn(Self, f32) -> Self) -> AnimationElement<Self>` (`:98`). Easings are `gpui::ease_in_out`, `linear`, `quadratic`, `bounce(..)`, `pulsating_between(..)` (`:545-590`).
- **Reduced motion:** `App::reduce_motion() -> bool` and `App::set_reduce_motion(bool)` (`gpui/app.rs:1518,1524`). `with_animation` renders statically when it is set: the end state for one-shot animations, the start state for repeating ones (`gpui/elements/animation.rs:89-95`).
- gpui itself never reads the OS setting. `gpui_base::init`, called by `gpui_component::init`, reads it: `SPI_GETCLIENTAREAANIMATION` on Windows, NSWorkspace on macOS, the XDG portal on Linux (`base/reduce_motion.rs:1-25`). Windows and macOS read it **only at init**. Call `gpui_base::apply_system_reduce_motion(cx)` to re-read (`base/reduce_motion.rs:68`). Override with `gpui_base::set_reduce_motion_preference(ReduceMotionPreference, cx)` (`:85,111`). Both need a direct `gpui-base` dependency, because gpui-component does not re-export them.

```rust
// probe:511-521
div().id("fade-in").child("fades in").with_animation(
    "fade-in-anim",
    Animation::new(Duration::from_millis(250)).with_easing(ease_in_out),
    |el, t| el.opacity(t),
),
```

---

## 4. Pitfalls and surprises

1. **Call `gpui_component::init(cx)` before opening any window.** Root captures its plugin factories when it is created (`base/root.rs:56-73`).
2. **The window root must be `gpui_component::Root`** (= `gpui_base::Root`). Return `cx.new(|cx| Root::new(view, window, cx))` from `open_window`. Otherwise dialogs, notifications and tooltips panic with `ROOT_MISSING`. Dialogs and toasts render automatically, so you don't add layer elements.
3. **There are two `IconName` enums.** `gpui_component::IconName` has only the 101 default icons: no `House`, `Clock`, `X`, `Pin`, `ZoomIn` and so on. Use `gpui_kit_assets::IconName`, and serve the extra SVGs with `icon_assets!` or `AllAssets`. Otherwise they silently fail to render.
4. **gpui-component brings no icon data with it.** It depends on gpui-kit-assets with `default-features = false`. Add `gpui-kit-assets` (default feature `bundled`) yourself and call `.with_assets(...)`.
5. **Custom theme colors are reset by `Theme::change` and `sync_system_appearance`.** Re-apply them after every mode switch, or register a ThemeConfig. Edit through `Theme::update`, not `global_mut`.
6. **Deprecations in 0.3.0:** use `on_scroll` / `ScrollEvent` instead of `on_scroll_wheel` / `ScrollWheelEvent`. `uniform_list` takes no view entity, so use `cx.processor`. There is no `background_spawn` on App or Context.
7. **The `image` crate is not re-exported** by gpui. Add `image = "0.25"` (`default-features = false` is enough for `Frame`/`RgbaImage`). The bytes you hand to `RenderImage` are **BGRA**. Call `cx.drop_image` when replacing an image.
8. **Switch and Checkbox are controlled:** `on_click(&bool)` reports the requested value, so store it and `cx.notify()`. The Sidebar's collapsed state and `TabBar::selected_index` are also caller-owned.
9. **`Theme::sync_system_appearance` should take the window** (`Some(window)`). The source notes that `cx.window_appearance()` is unreliable on Linux (`comp/theme/mod.rs:386-387`).
10. **Features and weight.** gpui-component's only default feature is `gpui-pre`, the upstream GPUI backend; `gpui-fast` is an alternative backend.
    - Opt-in and **off by default**: `tree-sitter` and the `tree-sitter-<lang>` features, `syntect`, `speech` (cpal / SFSpeech / WinRT), `inspector`, `decimal` (`comp/../Cargo.toml` `[features]`).
    - Not optional: lsp-types, markdown, jiff, notify, ropey, rust-i18n, schemars, similar, regex and uuid; html5ever and markup5ever_rcdom through gpui-base; AccessKit through gpui. You cannot turn these off.
    - `inspector` code is compiled into every **debug** build (`#[cfg(any(feature = "inspector", debug_assertions))]`, `comp/lib.rs:14-15`).
11. **Debug artifacts are huge on Windows.** Rough rlib sizes: gpui 350 MB, gpui-component 355 MB, gpui-base 330 MB, windows 300 MB. The linked debug PDB for this small probe was about 470 MB, and the build failed with `LNK1318 ... LIMIT (12)` when the disk was nearly full. `strip = "debuginfo"` does not help on MSVC, because rustc still passes `/DEBUG`. The probe uses a `build.rs` with `cargo:rustc-link-arg-bins=/DEBUG:NONE` and `[profile.dev.package.kitprobe] debug = false`. Both affect only the final binary, so dependency artifacts are reused. For a real app, consider `[profile.dev] debug = "line-tables-only"`, which rebuilds everything once.
12. **Feature unification can rebuild gpui.** Adding `gpui-kit-assets` with default features turns on `bundled` (rust-embed). That changed the hashes of gpui, gpui-base, gpui_platform_windows and gpui-component, which then needed a fresh ~1.2 GB build. Settle the final dependency set early.
13. **Dialog builders are render closures.** `open_dialog`'s closure runs again on each rebuild. Create `InputState` and other entities outside it (`comp/window_ext.rs:40-74`).
