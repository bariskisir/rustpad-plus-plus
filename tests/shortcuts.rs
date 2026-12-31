use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::{
    Entity, Keystroke, Modifiers, PlatformInput, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px,
};

fn start(cx: &mut TestAppContext) -> (Entity<Pad>, &mut VisualTestContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx))
}

fn wheel(cx: &mut VisualTestContext, y: f32, direction: f32, control: bool, shift: bool) {
    cx.run_until_parked();
    cx.update(|w, cx| {
        w.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: point(px(260.), px(y)),
                modifiers: Modifiers { control, shift, ..Default::default() },
                delta: ScrollDelta::Lines(if shift { point(direction, 0.) } else { point(0., direction) }),
                ..Default::default()
            }),
            cx,
        );
    });
}

#[gpui_kit::test]
fn editor_wheel_and_keyboard(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "abc\n".repeat(500), false, w, cx);
        pad.highlight(0..0, cx)
    });
    wheel(cx, 190., 3., true, false);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 1));
    wheel(cx, 190., -3., false, false);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 1));
    wheel(cx, 190., -3., true, false);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 0));
    cx.simulate_keystrokes("ctrl-=");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.zoom(false), 1));
    cx.simulate_keystrokes("ctrl-/");
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.zoom(false), 0);
        pad.dispatch("SEARCH_FIND", w, cx)
    });
    wheel(cx, 190., 3., true, false);
    pad.update_in(cx, |pad, w, cx| {
        assert_eq!(pad.zoom(false), 0);
        pad.cancel(w, cx)
    });
}

#[gpui_kit::test]
fn tab_wheel_and_shortcuts(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("ctrl-n ctrl-n");
    wheel(cx, 67., -3., true, false);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 0));
    wheel(cx, 67., -3., true, true);
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 2));
    wheel(cx, 67., 3., false, true);
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 1);
        assert_eq!(pad.doc().name, "new 3")
    });
    cx.simulate_keystrokes("ctrl-pageup");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 0));
}

#[gpui_kit::test]
fn line_shortcuts_and_remapping(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "α\nβ\nγ".into(), false, w, cx);
        pad.highlight(3..3, cx)
    });
    cx.simulate_keystrokes("ctrl-t");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "β\nα\nγ"));
    cx.simulate_keystrokes("ctrl-shift-l");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).value().as_str(), "β\nγ");
        pad.settings.shortcuts.insert("FILE_NEW".into(), "Ctrl+D".into());
    });
    cx.simulate_keystrokes("ctrl-d");
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.docs.len(), 2));
}
#[gpui_kit::test]
fn menu_bindings_resolve_to_their_commands(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, _, _| {
        for item in catalog::menus().iter().flat_map(catalog::Menu::all) {
            for label in &item.keys {
                let mut key = label.as_str();
                let mut modifiers = Modifiers::default();
                for (prefix, flag) in [
                    ("Ctrl+", &mut modifiers.control),
                    ("Alt+", &mut modifiers.alt),
                    ("Shift+", &mut modifiers.shift),
                ] {
                    if let Some(rest) = key.strip_prefix(prefix) {
                        *flag = true;
                        key = rest;
                    }
                }
                let k = Keystroke { modifiers, key: key.to_lowercase(), key_char: None };
                assert_eq!(pad.key_command(&k), Some(item.id.as_str()), "{label}");
            }
        }
    });
}

#[gpui_kit::test]
fn split_view_zoom(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        pad.dispatch("VIEW_ZOOMIN", w, cx);
        assert_eq!((pad.zoom(false), pad.zoom(true)), (0, 1));
        pad.dispatch("VIEW_ZOOM_SYNC", w, cx);
        assert!(pad.checked("VIEW_ZOOM_SYNC"));
        assert_eq!((pad.zoom(false), pad.zoom(true)), (1, 1));
        for _ in 0..100 {
            pad.dispatch("VIEW_ZOOMOUT", w, cx);
        }
        assert_eq!(pad.zoom(false) + i32::from(pad.settings.font_size()), 6);
        assert_eq!(pad.zoom(false), pad.zoom(true));
    })
}
#[gpui_kit::test]
fn switcher_commits_on_release_and_cancels_on_escape(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("ctrl-n ctrl-n ctrl-tab");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 2);
        assert_eq!(pad.workspace.switching.len(), 3);
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_modifiers_change(Modifiers::default());
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 2));
    cx.simulate_keystrokes("ctrl-tab");
    cx.simulate_modifiers_change(Modifiers::default());
    pad.update_in(cx, |pad, _, _| assert_eq!(pad.active, 1));
    cx.simulate_keystrokes("ctrl-tab");
    cx.simulate_modifiers_change(Modifiers::default());
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 2);
        pad.settings.options.insert("CHECK_STYLEMRU".into(), false);
    });
    cx.simulate_keystrokes("ctrl-tab");
    cx.simulate_modifiers_change(Modifiers::default());
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 0);
        pad.settings.options.insert("CHECK_ENABLEDOCSWITCHER".into(), false);
    });
    cx.simulate_keystrokes("ctrl-shift-tab");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 2);
        assert!(pad.workspace.switching.is_empty());
    });
}
#[gpui_kit::test]
fn right_wheel_switches_without_opening_menu(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    cx.simulate_keystrokes("ctrl-n ctrl-n");
    let position = point(px(260.), px(190.));
    cx.simulate_event(gpui_kit::MouseDownEvent {
        position,
        button: gpui_kit::MouseButton::Right,
        ..Default::default()
    });
    wheel(cx, 190., -3., false, false);
    pad.update_in(cx, |pad, _, _| assert!(pad.workspace.wheel_switch));
    cx.simulate_event(gpui_kit::MouseUpEvent {
        position,
        button: gpui_kit::MouseButton::Right,
        ..Default::default()
    });
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.active, 1);
        assert!(pad.workspace.right_down.is_none());
        assert!(pad.workspace.switching.is_empty());
    });
}
#[gpui_kit::test]
fn overtype_and_paragraph_selection(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "αβ\n\nxyz\na".into(), false, w, cx);
        pad.highlight(0..0, cx);
        pad.focus(w, cx);
    });
    cx.simulate_keystrokes("insert k l m");
    pad.update_in(cx, |pad, _, cx| {
        assert!(pad.workspace.overtype);
        assert_eq!(pad.input().read(cx).value().as_str(), "klm\n\nxyz\na");
    });
    cx.simulate_keystrokes("insert ctrl-]");
    pad.update_in(cx, |pad, _, cx| {
        assert!(!pad.workspace.overtype);
        assert_eq!(pad.input().read(cx).cursor(), 5);
    });
    cx.simulate_keystrokes("ctrl-shift-[");
    pad.update_in(cx, |pad, _, cx| {
        assert_eq!(pad.input().read(cx).selected_range(), 0..5);
        assert_eq!(pad.input().read(cx).cursor(), 0);
    });
}
#[gpui_kit::test]
fn rectangular_keyboard_edit(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.replace(0..0, "aαc\nbβd\ncγe".into(), false, w, cx);
        pad.highlight(1..1, cx);
        pad.focus(w, cx);
    });
    cx.simulate_keystrokes("alt-shift-down alt-shift-down alt-shift-right");
    pad.update_in(cx, |pad, _, cx| {
        let input = pad.input();
        let input = input.read(cx);
        assert!(pad.selection().rectangle.is_some());
        assert_eq!(input.selected_range(), 1..3);
    });
    cx.simulate_keystrokes("k");
    pad.update_in(cx, |pad, _, cx| assert_eq!(pad.input().read(cx).value().as_str(), "akc\nbkd\ncke"));
}

#[gpui_kit::test]
fn ctrl_tab_tracks_independent_copies_with_or_without_the_switcher(cx: &mut TestAppContext) {
    let (pad, cx) = start(cx);
    pad.update_in(cx, |pad, w, cx| {
        pad.dispatch("VIEW_CLONE_TO_ANOTHER_VIEW", w, cx);
        assert!(pad.workspace.right_active);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-tab");
    pad.update_in(cx, |pad, _, _| {
        assert_eq!(pad.workspace.switching.len(), 2);
        assert_ne!(pad.workspace.switching[0], pad.workspace.switching[1]);
    });
    cx.simulate_modifiers_change(Modifiers::default());
    pad.update_in(cx, |pad, _, _| {
        assert!(!pad.workspace.right_active);
        pad.settings.options.insert("CHECK_ENABLEDOCSWITCHER".into(), false);
    });
    cx.simulate_keystrokes("ctrl-shift-tab");
    pad.update_in(cx, |pad, _, _| {
        assert!(pad.workspace.right_active);
        assert!(pad.workspace.switching.is_empty());
    });
}
