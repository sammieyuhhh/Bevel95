//! No Bevel95 window opens with its buttons off the screen (an outside review of 2026-12-16: at size
//! 2 on a 1366 x 768 screen Windows 7's Taskbar and Start Menu Properties needed 922 rows and Date
//! and Time 964). The kit's host opens and re-themes every window at `Scale::fitting`: the person's
//! size where the window fits the work area, else the largest that does (quarter steps under the 7 and
//! Vista dress, whole steps elsewhere), for its drawing and hit-testing alike. Here every kind of form
//! the bar opens is laid out and checked at every size from 1 to 8 on that screen.

use bevel_core::aero_controls::Glass;
use bevel_core::config::{StartOptions, TaskbarOptions};
use bevel_core::fb::Framebuffer;
use bevel_core::kit::Form;
use bevel_core::properties::Values;
use bevel_core::scale::Scale;
use bevel_core::text::Fonts;
use bevel_core::theme::{BarStyle, Depth, Era};

/// Settings as a fresh copy has them, in `era` under `style`.
fn values(era: Era, style: BarStyle, aero: bool) -> Values {
    Values {
        options: TaskbarOptions::default(),
        start: StartOptions::default(),
        era,
        colors: Depth::TrueColor,
        scale: Scale::whole(2),
        start_with_windows: true,
        clock_offset: 0,
        desktop: true,
        programs: bevel_core::programs::Shown::Everything,
        windows_key: bevel_core::config::WindowsKey::Find,
        win_e_classic: true,
        quick_search_all: false,
        battery_percent: false,
        update_check: true,
        windows_display: false,
        seven_aero: aero,
        seven_color: bevel_core::seven::glass::Colorization::default(),
        seven_transparency: true,
        xp_upscaled: false,
        seven_upscaled: true,
        seven_smooth_letters: true,
        vista_upscaled: true,
        vista_smooth_letters: true,
        portable: false,
        desktop_shortcuts: false,
        pointers: Default::default(),
        monitor_lines: bevel_core::monitor_lines::Strength::Off,
        folder_tabs: bevel_core::folder::tabs::Place::Off,
        folder_tabs_close: bevel_core::folder::tabs::CloseAt::End,
        bar_style: style,
        quick_launch: bevel_core::quick_launch::on_by_default(era),
        group: true,
    }
}

/// 1366 x 768 less a bar of 40 rows (7's at 100%; a larger bar leaves less, which `fitting` reads
/// from the real work area).
const ROOM: (i32, i32) = (1366, 728);

fn fonts() -> Fonts<'static> {
    Fonts { regular: bevel_core::text::tahoma_cleartype(false), bold: bevel_core::text::tahoma_cleartype(true) }
}

fn glass(basic: bool, vista: bool) -> Glass {
    Glass { glass: Framebuffer::new(1, 1, 0xFF6F_8DB4), at: (0, 0), screen: (1366, 768), basic: basic || vista, active: true, vista }
}

/// A window made and laid out with the fonts: its size at 1x.
type Measure = Box<dyn FnMut(&Fonts) -> (i32, i32)>;

/// Each window's name, its size at 1x after layout, and whether its look is drawn at every quarter size.
fn windows() -> Vec<(String, (i32, i32), bool)> {
    use bevel_core::seven::framed::SevenFramed;
    let f = fonts();
    let mut out = Vec::new();
    let mut add = |name: &str, mut w: Measure, quarters: bool| {
        out.push((name.to_string(), w(&f), quarters));
    };
    for (basic, vista) in [(false, false), (true, false), (true, true)] {
        let tag = if vista { "vista" } else if basic { "7 basic" } else { "7 aero" };
        add(
            &format!("Shut Down Windows ({tag})"),
            Box::new(move |f| {
                let mut w = bevel_core::seven::shut_down::ShutDownWindow::new(bevel_core::seven::shut_down::Choice::ShutDown, glass(basic, vista), true);
                w.layout(f);
                w.size()
            }),
            true,
        );
        add(
            &format!("Run ({tag})"),
            Box::new(move |f| {
                let mut w = SevenFramed::new(bevel_core::dialog::DialogWindow::new(bevel_core::dialog::Dialog::new_seven_run(), Vec::new()), Some(glass(basic, vista)));
                w.layout(f);
                w.size()
            }),
            true,
        );
        add(
            &format!("About ({tag})"),
            Box::new(move |f| {
                let mut w = SevenFramed::new(bevel_core::about::AboutWindow::new(Era::Win2000, "1a2b3c4"), Some(glass(basic, vista)));
                w.layout(f);
                w.size()
            }),
            true,
        );
        add(
            &format!("Welcome ({tag})"),
            Box::new(move |f| {
                let welcome = bevel_core::welcome::Welcome::new(bevel_core::welcome::Answers::default(), Scale::whole(1));
                let mut w = SevenFramed::new(bevel_core::welcome::WelcomeWindow::new(welcome, f.regular), Some(glass(basic, vista)));
                w.layout(f);
                w.size()
            }),
            true,
        );
        add(
            &format!("Quick Search ({tag})"),
            Box::new(move |f| {
                let mut w = SevenFramed::new(bevel_core::find::FindWindow::new(Era::Win2000, Vec::new(), true), Some(glass(basic, vista)));
                w.layout(f);
                w.size()
            }),
            true,
        );
        for (sheet, page) in [(bevel_core::properties::Sheet::Bevel95, 0), (bevel_core::properties::Sheet::Bevel95, 1), (bevel_core::properties::Sheet::Taskbar, 0)] {
            add(
                &format!("{sheet:?} sheet, page {page} ({tag})"),
                Box::new(move |f| {
                    let style = if vista { BarStyle::Vista } else { BarStyle::Seven };
                    let mut p = bevel_core::properties::Properties::new(sheet, Era::Win2000, values(Era::Win2000, style, !basic));
                    p.show_page(page);
                    let mut w = bevel_core::properties::PropertiesWindow::new(p, f);
                    w.seven = Some(glass(basic, vista));
                    w.layout(f);
                    w.size()
                }),
                true,
            );
        }
        if !vista {
            add(
                &format!("7's Taskbar and Start Menu Properties ({tag})"),
                Box::new(move |f| {
                    let mut w = bevel_core::seven::taskbar_props::SevenTaskbarWindow::new(false, true, glass(basic, false));
                    w.layout(f);
                    w.size()
                }),
                true,
            );
            add(
                &format!("7's Date and Time ({tag})"),
                Box::new(move |f| {
                    let now = bevel_core::datetime::Moment { year: 2026, month: 12, day: 16, hour: 10, minute: 9, second: 30 };
                    let mut w = bevel_core::seven::date_time::SevenDateTime::new(now, "(UTC) Coordinated Universal Time".into(), None, glass(basic, false));
                    w.layout(f);
                    w.size()
                }),
                true,
            );
        }
    }
    // The classic looks' windows (whole steps).
    for era in Era::ALL {
        add(
            &format!("Run ({era:?})"),
            Box::new(move |f| {
                let mut w = bevel_core::dialog::DialogWindow::new(bevel_core::dialog::Dialog::new(bevel_core::dialog::DialogKind::Run, era), Vec::new());
                w.layout(f);
                w.size()
            }),
            false,
        );
        add(
            &format!("Shut Down ({era:?})"),
            Box::new(move |f| {
                let mut w = bevel_core::dialog::DialogWindow::new(bevel_core::dialog::Dialog::new(bevel_core::dialog::DialogKind::ShutDown, era), Vec::new());
                w.layout(f);
                w.size()
            }),
            false,
        );
        for sheet in [bevel_core::properties::Sheet::Bevel95, bevel_core::properties::Sheet::Taskbar] {
            add(
                &format!("{sheet:?} sheet ({era:?})"),
                Box::new(move |f| {
                    let p = bevel_core::properties::Properties::new(sheet, era, values(era, BarStyle::Classic, false));
                    let mut w = bevel_core::properties::PropertiesWindow::new(p, f);
                    w.layout(f);
                    w.size()
                }),
                false,
            );
        }
        add(
            &format!("Date/Time Properties ({era:?})"),
            Box::new(move |f| {
                let shown = bevel_core::datetime::Moment { year: 2026, month: 12, day: 16, hour: 10, minute: 9, second: 30 };
                let d = bevel_core::datetime::DateTime::new(era, shown, "Pacific Standard Time".to_string());
                let mut w = bevel_core::datetime::DateTimeWindow::new(d, f);
                w.layout(f);
                w.size()
            }),
            false,
        );
    }
    out
}

#[test]
fn every_window_fits_a_1366_by_768_screen_at_every_size() {
    let all = windows();
    assert!(all.len() >= 40, "{} windows", all.len());
    let mut smaller = Vec::new();
    for (name, (w, h), quarters) in &all {
        assert!(*w <= ROOM.0 && *h <= ROOM.1, "{name}: {w} x {h} does not fit even at size 1");
        for q in 4..=32 {
            let want = Scale::from_quarters(q);
            let got = want.fitting((*w, *h), ROOM, *quarters);
            assert!(got.len(*w) <= ROOM.0 && got.len(*h) <= ROOM.1, "{name} at {want}: {got} still too large");
            assert!(got.quarters() <= q, "{name}: never larger than asked");
            if *quarters {
                // The largest quarter size that fits: one more quarter would not.
                let next = Scale::from_quarters(got.quarters() + 1);
                assert!(got == want || next.len(*w) > ROOM.0 || next.len(*h) > ROOM.1, "{name} at {want}: {got} is not the largest");
            } else {
                assert!(got == want || got.is_whole(), "{name} at {want}: whole steps");
            }
            if got != want && q == 8 {
                smaller.push(format!("{name} -> {got}"));
            }
        }
    }
    // The review's two windows open smaller at 2 (at 1.5: their buttons on the screen).
    for name in ["7's Taskbar and Start Menu Properties (7 aero)", "7's Date and Time (7 aero)"] {
        assert!(smaller.iter().any(|s| s.starts_with(name) && s.ends_with("1.5")), "{name}: {smaller:?}");
    }
}

/// `Scale::fitting` itself: the size where it fits, else the largest below in the steps asked, never
/// below 1.
#[test]
fn fitting_takes_the_largest_size_that_fits() {
    let room = (1366, 728);
    assert_eq!(Scale::from_quarters(8).fitting((414, 461), room, true), Scale::from_quarters(6));
    assert_eq!(Scale::from_quarters(8).fitting((414, 461), room, false), Scale::ONE);
    assert_eq!(Scale::from_quarters(8).fitting((300, 200), room, false), Scale::from_quarters(8));
    assert_eq!(Scale::from_quarters(16).fitting((474, 261), room, false), Scale::whole(2));
    assert_eq!(Scale::from_quarters(16).fitting((2000, 2000), room, true), Scale::ONE, "never below 1");
}
