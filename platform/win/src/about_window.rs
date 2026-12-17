//! About Bevel95: the bar's Bevel95 > About Bevel95 and Quick Search's "About Bevel95" open it
//! (`bevel_core::about::AboutWindow`, a window of the control kit), in the middle of the bar's
//! screen, as the bar's other windows open. OK, Esc and the title bar's X close it. Support
//! Bevel95... asks Windows to open the one fixed page `about::SUPPORT_URL` in the person's
//! browser and leaves the window open; nothing else in Bevel95 ever asks for it.

use bevel_core::about::{AboutWindow, Part, SupportAsks};
use bevel_core::seven::framed::SevenFramed;

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::util::take_focus;

/// (Under the 7 style in Windows 7's frame and dialog look: `kit::seven_glass`.)
pub struct AboutHost {
    form: SevenFramed<AboutWindow>,
}

impl Hosted for AboutHost {
    type F = SevenFramed<AboutWindow>;
    fn form(&self) -> &SevenFramed<AboutWindow> {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SevenFramed<AboutWindow> {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Ok | Part::Close => close(),
            Part::Support | Part::Updates => open_page(part),
        }
    }
}

/// The Support and Check for updates buttons: Windows opens the button's one fixed page
/// (`about::page_of`) in the person's browser (opening a page is the browser's request, not Bevel95's;
/// Bevel95's own requests are only the check for a new version, `update_check`). The window stays
/// open. At most once a second (`SupportAsks`): a held key's repeats are left out.
pub fn open_page(part: Part) {
    let Some(page) = bevel_core::about::page_of(part) else { return };
    thread_local! {
        static ASKS: std::cell::Cell<(std::time::Instant, SupportAsks)> =
            std::cell::Cell::new((std::time::Instant::now(), SupportAsks::default()));
    }
    let may = ASKS.with(|cell| {
        let (since, mut asks) = cell.get();
        let now = u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX);
        let may = asks.ask(now);
        cell.set((since, asks));
        may
    });
    if !may {
        return;
    }
    let what = if part == Part::Updates { "the latest release page" } else { "the support page" };
    log(&format!("About Bevel95: {what} was asked for"));
    if !crate::window_list::start(page) {
        log(&format!("About Bevel95: Windows could not open {what}"));
    }
}

/// Opens the window (if it is open already, it comes forward).
pub fn open() {
    if let Some(hwnd) = kit::hwnd::<AboutHost>() {
        take_focus(hwnd);
        return;
    }
    let Some((era, m)) = with_app(|app| (app.era, app.monitor)) else {
        return;
    };
    let mut form = AboutWindow::new(era, bevel_winkit::BUILD);
    // "Version <x> is available." while the check knows a newer version (brief 125).
    form.set_newer(crate::update_check::newer());
    let place = |w: i32, h: i32| (m.left + (m.right - m.left - w) / 2, m.top + (m.bottom - m.top - h) / 2);
    let seven = kit::seven_glass();
    let framed = seven.is_some();
    if kit::open_framed(AboutHost { form: SevenFramed::new(form, seven) }, framed, place).is_some() {
        log("opened About Bevel95");
    }
}

pub fn close() {
    kit::close::<AboutHost>();
}

/// The bar's look, colors or size changed: an open window closes (it belongs to the old look).
pub fn look_changed() {
    if kit::hwnd::<AboutHost>().is_some() {
        close();
    }
}
