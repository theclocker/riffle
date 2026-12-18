//! Right-click and drop-down menus.
//!
//! Every command reachable by keyboard is also reachable here or on a
//! visible button, so the whole app works with a mouse alone. Menus talk to
//! the workspace through a weak handle, since they outlive a render pass.

use std::path::{Path, PathBuf};

use gpui::{Context, WeakEntity, Window};
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit_assets::IconName;
use riffle_library::Route;

use crate::workspace::{IfAlive as _, Workspace};

/// A menu entry that runs `action` on the workspace.
pub(super) fn command(
    label: &str,
    icon: IconName,
    workspace: &WeakEntity<Workspace>,
    action: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) -> PopupMenuItem {
    let workspace = workspace.clone();
    PopupMenuItem::new(label.to_owned())
        .icon(icon)
        .on_click(move |_, window, cx| {
            workspace
                .update(cx, |this, cx| action(this, window, cx))
                .if_alive();
        })
}

/// The right-click menu of a tab document.
pub(super) fn document_menu(
    menu: PopupMenu,
    path: &Path,
    favorite: bool,
    workspace: &WeakEntity<Workspace>,
) -> PopupMenu {
    let target = path.to_path_buf();
    let with = |action: fn(&mut Workspace, &Path, &mut Window, &mut Context<Workspace>)| {
        let target = target.clone();
        move |this: &mut Workspace, window: &mut Window, cx: &mut Context<Workspace>| {
            this.select(&target, cx);
            action(this, &target, window, cx);
        }
    };
    menu.item(command(
        "Open",
        IconName::BookOpen,
        workspace,
        with(Workspace::activate),
    ))
    .item(command(
        "Quick look",
        IconName::Eye,
        workspace,
        with(|this, _, _, cx| this.show_quick_look(cx)),
    ))
    .separator()
    .item(command(
        "Print…",
        IconName::Printer,
        workspace,
        with(|this, _, window, cx| this.print(window, cx)),
    ))
    .item(command(
        "Save as PDF or images…",
        IconName::FileDown,
        workspace,
        with(|this, _, window, cx| this.print(window, cx)),
    ))
    .separator()
    .item(command(
        if favorite {
            "Remove from Favorites"
        } else {
            "Add to Favorites"
        },
        IconName::Star,
        workspace,
        with(Workspace::toggle_favorite),
    ))
    .item(command(
        "Show in folder",
        IconName::FolderOpen,
        workspace,
        with(|_, path, _, cx| cx.reveal_path(path)),
    ))
}

/// The right-click menu of a folder (sidebar rows and folder cards).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "two independent facts about the folder"
)]
pub(super) fn folder_menu(
    menu: PopupMenu,
    folder: &Path,
    pinned: bool,
    library_root: bool,
    workspace: &WeakEntity<Workspace>,
) -> PopupMenu {
    let open = folder.to_path_buf();
    let pin = folder.to_path_buf();
    let reveal = folder.to_path_buf();
    let mut menu = menu
        .item(command(
            "Open",
            IconName::FolderOpen,
            workspace,
            move |this, window, cx| {
                this.navigate(Route::Folder { path: open.clone() }, window, cx);
            },
        ))
        .item(command(
            if pinned {
                "Unpin from sidebar"
            } else {
                "Pin to sidebar"
            },
            if pinned {
                IconName::PinOff
            } else {
                IconName::Pin
            },
            workspace,
            move |this, _, cx| this.toggle_pinned(&pin, cx),
        ))
        .item(command(
            "Show in folder",
            IconName::ExternalLink,
            workspace,
            move |_, _, cx| {
                cx.reveal_path(&reveal);
            },
        ));
    if library_root {
        let remove: PathBuf = folder.to_path_buf();
        menu = menu.separator().item(command(
            "Remove from libraries",
            IconName::Trash,
            workspace,
            move |this, _, cx| this.remove_library(&remove, cx),
        ));
    }
    menu
}
