#![cfg(test)]

use crate::support::app::App;
use crate::support::folder_of;
use crate::support::lent::{Lent, Nothing, lending};
use crate::support::{A_MOUSE_ALONE, A_TOUCH_SCREEN_ALONE, WHAT_POINTS};

#[test]
fn a_page_and_its_frame_of_another_site_are_told_of_a_mouse() {
    let app = App::of_pages(&[
        (
            "/",
            "<script>document.write(`<iframe src='http://my-app.localhost:${location.port}/frame'></iframe>`)</script>",
        ),
        ("/frame", "frame"),
    ]);
    let folder = folder_of("lent-mouse");
    let mut lent = Lent::of(&mut lending(&folder, &["127.0.0.1", "my-app.localhost"]));
    let page = lent.page_at(&app.origin);
    assert_eq!(lent.told_by(&page, WHAT_POINTS), A_MOUSE_ALONE);
    let frames = lent.frames_of(&page);
    assert_eq!(lent.told_by(&frames[0], WHAT_POINTS), A_MOUSE_ALONE);
}

#[test]
fn a_page_for_which_a_message_turns_a_touch_screen_on_is_told_of_it() {
    let folder = folder_of("lent-touch");
    let mut lent = Lent::beside(&folder);
    let page = lent.empty_page();
    lent.ask::<Nothing>(
        "Emulation.setTouchEmulationEnabled",
        &page.parts(r#"{"enabled": true}"#),
    );
    assert_eq!(lent.told_by(&page, WHAT_POINTS), A_TOUCH_SCREEN_ALONE);
}
