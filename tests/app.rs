use crate::{
    foundation::{Settings, catalog},
    state::Pad,
};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn editing_and_cancellation(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Settings::default() }, vec![], w, cx));
    cx.run_until_parked();
    pad.update_in(cx, |app, w, cx| {
        app.replace(0..0, "a\nb\nc".into(), true, w, cx);
        app.dispatch("EDIT_UPPERCASE", w, cx);
        assert_eq!(app.input().read(cx).value().as_str(), "A\nB\nC");
        assert!(app.doc().changed());
        app.dispatch("FILE_CLOSE", w, cx);
        assert_eq!(app.dialog, "close");
        app.answer("cancel", w, cx);
        assert_eq!(app.docs.len(), 1);
        app.dispatch("FILE_NEW", w, cx);
        assert_eq!(app.docs.len(), 2);
        app.dispatch("VIEW_TAB_PREV", w, cx);
        assert_eq!(app.active, 0);
        app.dispatch("SEARCH_FIND", w, cx);
        assert_eq!(app.dialog, "FIND");
        app.cancel(w, cx);
        app.dispatch("SEARCH_TOGGLE_BOOKMARK", w, cx);
        assert_eq!(app.doc().bookmarks.get_ranges(cx).len(), 1);
        app.dispatch("VIEW_WRAP", w, cx);
        assert!(app.checked("VIEW_WRAP"));
        assert!(!app.settings.wrap);
        assert!(!app.docs[1].wrap);
        assert!(!app.enabled("VIEW_SWITCHTO_OTHER_VIEW", cx));
    });
    cx.run_until_parked();
}
