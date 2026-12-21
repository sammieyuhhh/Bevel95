//! Exercise the window's real paint path without creating a window or a device context.
use super::*;
use bevel_core::fb::Rect;
use bevel_core::folder::{FolderWindow, art};
use bevel_core::luna;
use bevel_core::theme::{Era, WIN2000, WINXP};

struct TestWindow<F, const SECRET: bool>(F);
type Folder<const SECRET: bool> = TestWindow<FolderWindow, SECRET>;

impl<F: Form + 'static, const SECRET: bool> Hosted for TestWindow<F, SECRET> {
    type F = F;

    fn form(&self) -> &Self::F {
        &self.0
    }

    fn form_mut(&mut self) -> &mut Self::F {
        &mut self.0
    }

    fn activate(_: F::Part) {
        unreachable!()
    }

    fn holds_secret() -> bool {
        SECRET
    }
}

fn folder<const SECRET: bool>(xp: bool, scale: Scale, (w, h): (i32, i32)) -> Host<Folder<SECRET>> {
    if xp {
        luna::use_folder_masters();
    }
    let look = Look {
        theme: if xp { &WINXP } else { &WIN2000 },
        regular: bevel_core::text::stored("Tahoma", 11, false).unwrap(),
        bold: bevel_core::text::stored("Tahoma", 11, true).unwrap(),
        scale,
    };
    let icon = art::small_in(Era::Win2000, xp, art::Small::Folder);
    let size = (w, h - if xp { luna::TALLER } else { 0 });
    let mut form = FolderWindow::new(Era::Win2000, "Reports", icon.clone(), true, size);
    form.set_xp(xp);
    form.show_place("Reports", icon.clone(), true, "Reports", icon);
    form.status_bar = true;
    form.layout(&look.fonts());
    let host = window(TestWindow(form), look, (w, h));
    assert_eq!(host.luna, xp);
    host
}

fn window<H: Hosted>(hosted: H, look: Look, extent: (i32, i32)) -> Host<H> {
    let mut host = Host {
        hwnd: null_mut(),
        hosted,
        ctl: Controller::default(),
        look,
        caret_on: true,
        modal_owner: null_mut(),
        icons: [null_mut(); 2],
        resizable: true,
        leave_armed: false,
        origin: (0, 0),
        extent,
        luna: false,
        luna_hot: None,
        luna_held: None,
        luna_rec: RefCell::new(None),
        hot_at: None,
        hot_part: None,
        hot_area: None,
        buffers: Default::default(),
        parts: RefCell::new(Vec::new()),
        uses_parts: Cell::new(true),
    };
    host.find_luna();
    host.origin.1 = host.dy();
    host
}

// Compose into independent pictures as a reference for the host's reused storage.
fn full(host: &Host<Folder<false>>) -> Framebuffer {
    let form = host.hosted.form();
    let look = &host.look;
    let (w, h) = form.size();
    let mut client = Framebuffer::new(w, h, 0);
    let whole = look.scale.whole_number().unwrap_or(1);
    let ((((), records), icons), parts) = luna::parts(host.luna && look.scale.quarters() > 4, || {
        luna::with_icons(whole, || luna::record(|| form.paint(&mut client, look.theme, &look.fonts())))
    });
    if !host.luna {
        return look.scale.enlarge(&client);
    }
    let rec = luna::window_frame(records, (w, h)).unwrap();
    let dy = rec.taller();
    let mut framed = Framebuffer::new(w, h + dy, 0);
    framed.blit(&client, 0, dy);
    let mut ops: Vec<_> = parts.into_iter().map(|op| op.moved(0, dy)).collect();
    let (border, caption) = luna::with_icons(whole, || luna::paint(&mut framed, &rec, None, &look.regular));
    ops.extend(border);
    let mut out = look.scale.enlarge(&framed);
    luna::lay_masters(&mut out, &framed, &ops, look.scale);
    luna::lay_icons(&mut out, &icons, whole, (0, dy));
    luna::lay_icons(&mut out, &caption, whole, (0, 0));
    out
}

fn clip(r: Rect) -> RECT {
    RECT { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() }
}

fn draw(host: &mut Host<Folder<false>>, screen: &mut Framebuffer, region: Rect, exact: bool) {
    let mut shown = false;
    let mut source = null();
    host.paint(exact, clip(region), |fb, r, x, y| {
        assert!(!shown, "a failed partial paint must not present an intermediate picture");
        shown = true;
        source = fb.pixels.as_ptr();
        screen.blit_part(fb, r, x, y);
    });
    assert!(shown);
    if host.look.scale.whole_number() == Some(1) {
        assert_eq!(source, host.buffers.logical.pixels.as_ptr(), "1x should present the logical picture directly");
        assert!(host.buffers.scaled.pixels.is_empty());
    }
}

#[test]
fn reused_frames_match_separate_pictures_and_keep_their_allocations() {
    for xp in [false, true] {
        for q in [4, 5, 8] {
            let s = Scale::from_quarters(q);
            let mut host = folder::<false>(xp, s, (431, 283));
            let (w, h) = (s.len(431), s.len(283));
            let mut screen = Framebuffer::new(w, h, 0);
            let all = Rect::new(0, 0, w, h);
            draw(&mut host, &mut screen, all, false);
            assert!(screen == full(&host), "first paint at {q}/4, xp {xp}");
            let logical = host.buffers.logical.pixels.as_ptr();
            let scaled = host.buffers.scaled.pixels.as_ptr();
            host.buffers.logical.pixels.fill(0x1234_5678);
            host.buffers.scaled.pixels.fill(0x8765_4321);
            host.hosted.0.title = "New title".into();
            draw(&mut host, &mut screen, all, false);
            assert!(screen == full(&host), "second paint at {q}/4, xp {xp}");
            assert_eq!(logical, host.buffers.logical.pixels.as_ptr());
            assert_eq!(scaled, host.buffers.scaled.pixels.as_ptr());
            // An arbitrary exposure crossing the caption and the client, including a fractional origin.
            screen.pixels.fill(0);
            let part = Rect::new(7, 5, 133, 88);
            draw(&mut host, &mut screen, part, false);
            assert_eq!(screen.get(part.x - 1, part.y), 0, "outside the clip");
            let expected = full(&host);
            for y in part.y..part.bottom() {
                for x in part.x..part.right() {
                    assert_eq!(screen.get(x, y), expected.get(x, y), "({x},{y}) at {q}/4, xp {xp}");
                }
            }
        }
    }
}

#[test]
fn partial_paint_and_fallback_match_a_fresh_window() {
    for q in [4, 7, 8] {
        let s = Scale::from_quarters(q);
        let mut host = folder::<false>(false, s, (431, 283));
        let (w, h) = (s.len(431), s.len(283));
        let mut screen = Framebuffer::new(w, h, 0);
        let all = Rect::new(0, 0, w, h);
        draw(&mut host, &mut screen, all, false);
        assert!(host.buffers.valid);
        let dirty = host.hosted.0.set_help(Some("Selected files".into()));
        let status = host.screen_part(dirty[0]).unwrap();
        host.parts.replace(dirty);
        draw(&mut host, &mut screen, status, true);
        assert!(screen == full(&host), "status only at {q}/4");
        // The status can repaint in isolation, the title cannot. The failed second part
        // must discard the first attempt and present the new complete picture.
        let mut dirty = host.hosted.0.set_help(None);
        host.hosted.0.title = "Updated".into();
        dirty.push(Rect::new(2, 2, 130, 15));
        host.parts.replace(dirty);
        draw(&mut host, &mut screen, all, true);
        assert!(screen == full(&host), "fallback at {q}/4");
    }
}

#[test]
fn a_list_above_or_below_the_form_leaves_no_pixels_behind() {
    use bevel_core::dialog::{Dialog, DialogKind, DialogWindow};
    let look = folder::<false>(false, Scale::from_quarters(5), (320, 240)).look;
    let history = (0..16).map(|i| format!("Command {i}")).collect();
    let mut form = DialogWindow::new(Dialog::new(DialogKind::Run, Era::Win2000), history);
    form.layout(&look.fonts());
    let (w, h) = form.size();
    let mut host = window(TestWindow::<_, false>(form), look, (w, h));
    for bottom in [Some(i32::MAX), None, Some(1), None] {
        let form = &mut host.hosted.0;
        if let Some(limit) = bottom {
            form.screen_bottom = limit;
            form.open_list();
        } else {
            form.close_list(false);
        }
        let b = bounds(form, 0);
        host.origin = (-b.x, -b.y);
        host.extent = (b.w, b.h);
        let look = &host.look;
        let mut client = Framebuffer::new(w, h, 0);
        form.paint(&mut client, look.theme, &look.fonts());
        let mut logical = Framebuffer::new(b.w, b.h, 0);
        logical.blit(&client, -b.x, -b.y);
        if let Some(d) = form.drop_rect() {
            let mut list = Framebuffer::new(d.w, d.h, 0);
            form.paint_drop(&mut list, look.theme, &look.fonts());
            logical.blit(&list, d.x - b.x, d.y - b.y);
        }
        let expected = look.scale.enlarge(&logical);
        let all = Rect::new(0, 0, expected.width, expected.height);
        let mut screen = Framebuffer::new(expected.width, expected.height, 0);
        host.paint(false, clip(all), |fb, r, x, y| screen.blit_part(fb, r, x, y));
        assert!(screen == expected);
        assert_eq!(host.buffers.valid, bottom.is_none());
    }
}

/// GitHub issue 68: Run's list of earlier commands opened under every look, at sizes 1, 1.5, 2 and 4,
/// with one and with several commands (one of them long and not Latin), opened, moved in, closed:
/// the window is fitted to the form and its list as `reshape` fits it, then painted whole.
#[test]
fn runs_list_opens_and_paints_in_every_look_and_size() {
    use bevel_core::dialog::{Dialog, DialogKind, DialogWindow};
    use bevel_core::kit::Key;
    for xp in [false, true] {
        for q in [4, 6, 8, 16] {
            for n in [1usize, 3, 20] {
                let s = Scale::from_quarters(q);
                if xp {
                    luna::use_folder_masters();
                }
                let look = Look {
                    theme: if xp { &WINXP } else { &WIN2000 },
                    regular: bevel_core::text::stored("Tahoma", 11, false).unwrap(),
                    bold: bevel_core::text::stored("Tahoma", 11, true).unwrap(),
                    scale: s,
                };
                let mut history: Vec<String> = (0..n).map(|i| format!("command {i}")).collect();
                history[0] = "C:\\Program Files\\\u{4E2D}\u{6587}\\a very long folder name indeed\\program.exe /with /arguments".into();
                let dialog = if xp { Dialog::new_xp(DialogKind::Run) } else { Dialog::new(DialogKind::Run, Era::Win2000) };
                let mut form = DialogWindow::new(dialog, history);
                form.layout(&look.fonts());
                let (w, h) = form.size();
                let mut host = window(TestWindow::<_, false>(form), look, (w, h));
                for step in 0..6 {
                    {
                        let form = &mut host.hosted.0;
                        match step {
                            0 => form.screen_bottom = i32::MAX,
                            1 => form.open_list(),
                            2 | 3 => {
                                let _ = bevel_core::kit::Form::key(form, Key::Down, Default::default());
                            }
                            4 => form.close_list(true),
                            _ => {
                                form.screen_bottom = 1;
                                form.open_list();
                            }
                        }
                    }
                    let b = bounds(host.hosted.form(), host.dy());
                    host.origin = (-b.x, -b.y);
                    host.extent = (b.w, b.h);
                    assert!(host.origin.1 >= host.dy(), "XP's frame above the form stays in the window (xp {xp} step {step})");
                    let all = Rect::new(0, 0, s.len(b.w), s.len(b.h));
                    let mut shown = false;
                    host.paint(false, clip(all), |fb, r, _, _| {
                        assert!(r.right() <= fb.width && r.bottom() <= fb.height, "xp {xp} {q}/4 {n} step {step}");
                        shown = true;
                    });
                    assert!(shown, "xp {xp} {q}/4 {n} step {step}");
                }
            }
        }
    }
}

/// The same for Windows 7's own Run in Windows 7's frame (Aero and Basic), its parts laid from
/// their masters above size 1.
#[test]
fn sevens_run_list_opens_and_paints_at_every_size() {
    use bevel_core::aero_controls::Glass;
    use bevel_core::dialog::{Dialog, DialogWindow};
    use bevel_core::seven::framed::SevenFramed;
    bevel_core::aero_controls::set_upscaled(true);
    // (Vista's Run too since 2026-12-16: the same client in Vista Basic's frame, Vista's dress.)
    bevel_core::aero_controls::set_vista_upscaled(true);
    for (basic, vista) in [(false, false), (true, false), (true, true)] {
        for q in [4, 6, 8, 16] {
            let s = Scale::from_quarters(q);
            let look = Look {
                theme: if vista { &bevel_core::theme::VISTA_DIALOGS } else { &bevel_core::theme::WIN7_DIALOGS },
                regular: bevel_core::text::stored("Tahoma", 11, false).unwrap(),
                bold: bevel_core::text::stored("Tahoma", 11, true).unwrap(),
                scale: s,
            };
            let history = vec!["\u{4E2D}\u{6587} command".to_string(), "notepad".into(), "C:\\a\\long\\path\\to\\something.exe".into()];
            let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1920, 1080), basic, active: true, vista };
            let mut form = SevenFramed::new(DialogWindow::new(Dialog::new_seven_run(), history), Some(glass));
            form.layout(&look.fonts());
            let (w, h) = form.size();
            let mut host = window(TestWindow::<_, false>(form), look, (w, h));
            for step in 0..3 {
                match step {
                    0 => host.hosted.0.inner.screen_bottom = i32::MAX,
                    1 => host.hosted.0.inner.open_list(),
                    _ => {
                        host.hosted.0.inner.screen_bottom = 1;
                        host.hosted.0.inner.open_list();
                    }
                }
                let b = bounds(host.hosted.form(), host.dy());
                host.origin = (-b.x, -b.y);
                host.extent = (b.w, b.h);
                let all = Rect::new(0, 0, s.len(b.w), s.len(b.h));
                let mut shown = false;
                host.paint(false, clip(all), |_, _, _, _| shown = true);
                assert!(shown, "basic {basic} vista {vista} {q}/4 step {step}");
            }
        }
    }
}

/// Windows 7's and Vista's frame above size 1 drawn from the masters (2026-12-17): the host shows the
/// window as a layered window, and its picture is the core's (`kit_corners::sharp`: the corners the
/// frame master's own with their shares), premultiplied; see-through at the outermost corner pixel,
/// opaque in the middle; with Run's list open past the window, opaque over the list and see-through
/// beside it. At size 1 and in the classic looks it is not layered.
#[test]
fn sevens_frame_above_one_is_a_layered_picture_with_the_master_s_corners() {
    use bevel_core::aero_controls::Glass;
    use bevel_core::dialog::{Dialog, DialogWindow};
    use bevel_core::seven::framed::SevenFramed;
    bevel_core::aero_controls::set_upscaled(true);
    bevel_core::aero_controls::set_vista_upscaled(true);
    for (basic, vista) in [(false, false), (true, false), (true, true)] {
        for q in [4, 5, 6, 7, 8, 12] {
            let s = Scale::from_quarters(q);
            let theme = if vista { &bevel_core::theme::VISTA_DIALOGS } else { &bevel_core::theme::WIN7_DIALOGS };
            let look = Look { theme, regular: bevel_core::text::tahoma_cleartype(false).clone(), bold: bevel_core::text::tahoma_cleartype(true).clone(), scale: s };
            let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF6F_8DB4), at: (100, 100), screen: (1920, 1080), basic, active: true, vista };
            let mut form = SevenFramed::new(DialogWindow::new(Dialog::new_seven_run(), vec!["notepad".into()]), Some(glass));
            form.layout(&look.fonts());
            let (w, h) = form.size();
            let mut host = window(TestWindow::<_, false>(form), look, (w, h));
            assert_eq!(wants_layered(&host), q > 4, "basic {basic} vista {vista} {q}/4");
            if q == 4 {
                continue;
            }
            let (pixels, pw, ph) = host.paint_layered().expect("a picture");
            assert_eq!((pw, ph), (s.len(w), s.len(h)));
            let g = host.hosted.0.frame_glass().cloned().unwrap();
            let fonts = host.look.fonts();
            let (big, shares) = bevel_core::kit_corners::sharp((w, h), s, true, &g, |one| {
                bevel_core::aero_controls::dressed(vista, || host.hosted.0.paint(one, theme, &fonts))
            });
            let want = bevel_core::fb::premultiplied(&big, &shares);
            let differ = pixels.iter().zip(&want).filter(|(a, b)| a != b).count();
            assert_eq!(differ, 0, "basic {basic} vista {vista} {q}/4: the host's picture is the core's");
            assert_eq!(pixels[0] >> 24, 0, "see-through at the corner");
            assert_eq!(pixels[(ph / 2 * pw + pw / 2) as usize] >> 24, 255, "opaque in the middle");
            assert!(pixels.iter().any(|p| (1..255).contains(&(p >> 24))), "a soft edge");
            // Run's list open past the window's foot: the window is taller, the list opaque.
            host.hosted.0.inner.screen_bottom = i32::MAX;
            host.hosted.0.inner.open_list();
            let b = bounds(host.hosted.form(), host.dy());
            host.origin = (-b.x, -b.y);
            host.extent = (b.w, b.h);
            let (pixels, pw, ph) = host.paint_layered().expect("a picture");
            assert_eq!((pw, ph), (s.len(b.w), s.len(b.h)));
            let d = host.hosted.form().drop_rect().unwrap();
            let inside = s.rect(Rect::new(d.x + host.origin.0, d.y + host.origin.1, d.w, d.h));
            let at = |x: i32, y: i32| pixels[(y * pw + x) as usize] >> 24;
            assert_eq!(at(inside.x + inside.w / 2, inside.bottom() - 2), 255, "the list is opaque");
            if inside.right() + 1 < pw && inside.bottom() > s.len(h) {
                assert_eq!(at(pw - 1, inside.bottom() - 2), 0, "beside the list, past the window: see-through");
            }
        }
    }
    // A classic window: never.
    let host = folder::<false>(false, Scale::whole(2), (400, 300));
    assert!(!wants_layered(&host));
}

/// Run's list of earlier commands open above size 1 in the 7 and Vista dress drawn from the masters
/// (the outside review of 2026-12-17: the buttons' letters showed through it and the frame's bottom
/// crossed its seventh row): opening down past the window's foot and opening up past its top, every
/// pixel of the list in the host's picture is the list's 1x picture enlarged with its own rows'
/// letters at the final size, opaque; nothing of the window's letters, parts or frame.
#[test]
fn runs_open_list_shows_only_its_own_rows() {
    use bevel_core::aero_controls::Glass;
    use bevel_core::dialog::{Dialog, DialogWindow};
    use bevel_core::seven::framed::SevenFramed;
    bevel_core::aero_controls::set_upscaled(true);
    bevel_core::aero_controls::set_vista_upscaled(true);
    let history: Vec<String> = ["notepad", "calc", "mspaint", "cmd", "control", "regedit", "winver", "explorer", "write"].iter().map(|s| s.to_string()).collect();
    for (basic, vista) in [(false, false), (true, false), (true, true)] {
        for q in [5, 6, 8, 12] {
            for down in [true, false] {
                let name = format!("basic {basic} vista {vista} {q}/4 down {down}");
                let s = Scale::from_quarters(q);
                let theme = if vista { &bevel_core::theme::VISTA_DIALOGS } else { &bevel_core::theme::WIN7_DIALOGS };
                let look = Look { theme, regular: bevel_core::text::tahoma_cleartype(false).clone(), bold: bevel_core::text::tahoma_cleartype(true).clone(), scale: s };
                let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF6F_8DB4), at: (100, 100), screen: (1920, 1080), basic, active: true, vista };
                let mut form = SevenFramed::new(DialogWindow::new(Dialog::new_seven_run(), history.clone()), Some(glass));
                form.layout(&look.fonts());
                let (w, h) = form.size();
                let mut host = window(TestWindow::<_, false>(form), look, (w, h));
                host.hosted.0.inner.screen_bottom = if down { i32::MAX } else { 1 };
                host.hosted.0.inner.open_list();
                let b = bounds(host.hosted.form(), host.dy());
                host.origin = (-b.x, -b.y);
                host.extent = (b.w, b.h);
                let (pixels, pw, _) = host.paint_layered().expect("a picture");
                let d = host.hosted.form().drop_rect().expect("the list is open");
                assert!(if down { d.bottom() > h } else { d.y < 0 }, "{name}: the list reaches past the window");
                // The list alone: its 1x picture (the window's, enlarged) and its own rows' letters.
                let fonts = host.look.fonts();
                let mut list = Framebuffer::new(d.w, d.h, 0);
                let ((), own) = bevel_core::kit_letters::record(true, || {
                    luna::within((d.x, d.y), None, || bevel_core::aero_controls::dressed(vista, || host.hosted.0.paint_drop(&mut list, theme, &fonts)))
                });
                assert!(own.len() >= 9, "{name}: the rows' letters");
                let own: Vec<_> = own.into_iter().map(|op| op.moved(host.origin.0, host.origin.1)).collect();
                let mut clean = s.enlarge(&host.buffers.expanded);
                bevel_core::kit_letters::lay(&mut clean, &own, s);
                let r = s.rect(Rect::new(d.x + host.origin.0, d.y + host.origin.1, d.w, d.h));
                let mut differ = 0;
                for y in r.y..r.bottom() {
                    for x in r.x..r.right() {
                        if pixels[(y * pw + x) as usize] != (clean.get(x, y) | 0xFF00_0000) {
                            differ += 1;
                        }
                    }
                }
                assert_eq!(differ, 0, "{name}: {differ} pixels of the list are not its own");
            }
        }
    }
}

#[test]
fn a_small_exposure_keeps_capacity_but_restoring_a_large_window_releases_it() {
    let mut host = folder::<false>(false, Scale::whole(2), (960, 640));
    let render = |host: &mut Host<Folder<false>>, r: Rect| {
        host.paint(false, clip(r), |_, _, _, _| {});
        (host.buffers.logical.pixels.capacity(), host.buffers.scaled.pixels.capacity())
    };
    let large = render(&mut host, Rect::new(0, 0, 1920, 1280));
    assert_eq!(large, render(&mut host, Rect::new(12, 9, 1, 8)));
    host.extent = (320, 220);
    host.hosted.0.resize(host.extent, false);
    let all = Rect::new(0, 0, 640, 440);
    let small = render(&mut host, all);
    assert!(small.0 < large.0 && small.1 < large.1);
    assert_eq!(small, render(&mut host, all));
}

#[test]
fn sensitive_paints_keep_no_storage_even_after_a_clip() {
    for q in [4, 7, 8] {
        let s = Scale::from_quarters(q);
        let mut host = folder::<true>(false, s, (431, 283));
        for region in [Rect::new(0, 0, s.len(431), s.len(283)), Rect::new(3, 5, 73, 47)] {
            let mut shown = false;
            host.paint(false, clip(region), |fb, _, _, _| shown = !fb.pixels.is_empty());
            assert!(shown);
            assert!(!host.buffers.valid);
            assert_eq!(host.buffers.logical.pixels.capacity(), 0);
            assert_eq!(host.buffers.scaled.pixels.capacity(), 0);
        }
    }
}

#[test]
fn minimized_or_hidden_windows_keep_no_pictures_and_paint_the_same_after() {
    let held = |host: &Host<Folder<false>>| host.buffers.held();
    for xp in [false, true] {
        for q in [4, 8] {
            let s = Scale::from_quarters(q);
            let mut host = folder::<false>(xp, s, (431, 283));
            let (w, h) = (s.len(431), s.len(283));
            let all = Rect::new(0, 0, w, h);
            let mut before = Framebuffer::new(w, h, 0);
            draw(&mut host, &mut before, all, false);
            assert!(held(&host) > 0, "a shown window keeps its picture at {q}/4, xp {xp}");
            for (msg, wparam, lparam) in [
                (WM_SIZE, SIZE_MINIMIZED as WPARAM, 0),
                (WM_SHOWWINDOW, 0, 0),
            ] {
                host.message(msg, wparam, lparam);
                assert_eq!(held(&host), 0, "message {msg:#x} at {q}/4, xp {xp}");
                assert!(!host.buffers.valid);
                assert!(host.parts.borrow().is_empty());
                if msg == WM_SIZE {
                    host.message(WM_SIZE, SIZE_RESTORED as WPARAM, ((h as LPARAM) << 16) | w as LPARAM);
                } else {
                    host.message(WM_SHOWWINDOW, 1, 0);
                }
                let mut after = Framebuffer::new(w, h, 0);
                draw(&mut host, &mut after, all, false);
                assert!(after == before, "same pixels after message {msg:#x} at {q}/4, xp {xp}");
                assert!(held(&host) > 0);
            }
        }
    }
}

/// A Windows 7 Explorer window (`set_seven`, Aero glass, Details) of `size` (1x) with `n` made-up
/// files, as the folder program hosts it under the 7 look drawn from the masters.
fn seven_explorer(scale: Scale, size: (i32, i32), n: usize) -> Host<Folder<false>> {
    use bevel_core::aero_controls::Glass;
    use bevel_core::desktop_icons::{Item, Picture};
    bevel_core::aero_controls::set_upscaled(true);
    bevel_core::aero_controls::set_smooth_letters(true, true);
    let fonts = (bevel_core::text::segoe(12, false).clone(), bevel_core::text::segoe(12, true).clone());
    let look = Look { theme: &bevel_core::theme::WIN7_DIALOGS, regular: fonts.0, bold: fonts.1, scale };
    let mut glass = Framebuffer::new(size.0, size.1, 0xffb9d1ea);
    for y in 0..size.1 {
        for x in 0..size.0 {
            glass.set(x, y, 0xff5090bd + ((x + y) / 13) as u32 * 0x0001_0100);
        }
    }
    let pic = bevel_core::fb::Icon { width: 16, height: 16, pixels: vec![0; 256] };
    let dir = r"D:\Home\Scratch";
    let mut form = FolderWindow::new(Era::Win2000, "Scratch", pic.clone(), true, size);
    form.set_seven(Some(Glass { glass, at: (122, 74), screen: (1280, 720), basic: false, vista: false, active: true }), bevel_core::folder::Place::Folder(dir.into()));
    form.show_place("Scratch", pic.clone(), true, dir, pic);
    form.apply_view_state(&form.view_state());
    form.layout(&look.fonts());
    form.set_items(
        (0..n)
            .map(|i| Item {
                id: format!(r"{dir}\file {i:02}.txt"),
                name: format!("file {i:02}.txt"),
                picture: Picture::Own(None),
                folder: false,
                shortcut: false,
                type_name: "Text Document".into(),
                size: 1000 + 37 * i as u64,
                modified: 133_180_704_000_000_000 + i as u64 * 864_000_000_000,
            })
            .collect(),
    );
    form.layout(&look.fonts());
    window(TestWindow(form), look, size)
}

/// 2026-12-20: a Windows 7 Explorer window under Aero, painted whole as a layered window, keeps its
/// frame's glass band (`kit_corners::Band`): its rectangles lie in the frame (the caption and the
/// navigation row above the client, the sides, the bottom), never over the file list; a new glass
/// remade there changes only pixels inside them. A Basic frame keeps none.
#[test]
fn a_seven_explorer_keeps_only_its_frames_glass_to_remake_while_moving() {
    for q in [6, 8] {
        let s = Scale::from_quarters(q);
        let mut host = seven_explorer(s, (500, 340), 12);
        let (_, pw, ph) = host.paint_layered().expect("a picture");
        let band = host.buffers.band.clone().expect("Aero's frame keeps its glass band");
        let g = host.hosted.form().frame_glass().cloned().unwrap();
        // The file list (the client below the navigation row and the command bar): no rectangle there.
        let list = s.rect(Rect::new(40, 120, 400, 180));
        for r in &band.rects {
            assert!(r.right() <= pw && r.bottom() <= ph, "q {q}: {r:?}");
            let over = r.x < list.right() && list.x < r.right() && r.y < list.bottom() && list.y < r.bottom();
            assert!(!over, "q {q}: {r:?} reaches the file list {list:?}");
        }
        let mut other = g.clone();
        for p in other.glass.pixels.iter_mut() {
            *p ^= 0x0030_5070;
        }
        let new = bevel_core::kit_corners::refill(&band, &other);
        assert_eq!(new.len(), band.which.len());
        assert!(new.iter().all(|&(x, y, _)| band.rects.iter().any(|r| r.contains(x, y))));
        // Basic: none.
        host.hosted.0.seven_glass(bevel_core::aero_controls::Glass { basic: true, ..g });
        host.paint_layered();
        assert!(host.buffers.band.is_none(), "q {q}: Basic keeps no band");
    }
}

/// The cost of one whole picture of a Windows 7 Explorer window as a layered window, and of the
/// parts it is made of (run alone in release: `--ignored --exact --nocapture`).
#[test]
#[ignore = "headless cost of a 7 Explorer window's whole picture"]
fn seven_explorer_cost() {
    use std::hint::black_box;
    use std::time::Instant;
    for (w, h) in [(640, 400), (1280, 680)] {
        let mut host = seven_explorer(Scale::whole(2), (w, h), 40);
        assert!(wants_layered(&host));
        let mut times = Vec::new();
        for _ in 0..9 {
            let start = Instant::now();
            black_box(host.paint_layered());
            times.push(start.elapsed().as_micros());
        }
        times.sort_unstable();
        let one = {
            let form = host.hosted.form();
            let mut fb = Framebuffer::new(w, h, 0);
            let start = Instant::now();
            for _ in 0..5 {
                bevel_core::aero_controls::dressed(false, || form.paint(&mut fb, host.look.theme, &host.look.fonts()));
            }
            start.elapsed().as_micros() / 5
        };
        let band = host.buffers.band.clone().expect("a band");
        let g = host.hosted.form().frame_glass().cloned().unwrap();
        let mut refills = Vec::new();
        for _ in 0..9 {
            let start = Instant::now();
            black_box(bevel_core::kit_corners::refill(&band, &g));
            refills.push(start.elapsed().as_micros());
        }
        refills.sort_unstable();
        println!(
            "7 Explorer {w}x{h} at 2: whole layered picture p50 {} us (min {}, max {}); the 1x paint alone {one} us; the glass band alone ({} pixels) p50 {} us",
            times[4],
            times[0],
            times[8],
            band.which.len(),
            refills[4]
        );
    }
}

#[test]
#[ignore = "headless kit frame cost"]
fn frame_cost() {
    use std::hint::black_box;
    use std::time::Instant;
    for n in [1, 2] {
        let mut host = folder::<false>(true, Scale::whole(n), (1920, 1080));
        let all = clip(Rect::new(0, 0, 1920 * n, 1080 * n));
        let mut paint = |fresh| {
            if fresh {
                host.buffers = Default::default();
            }
            let start = Instant::now();
            host.paint(false, all, |fb, _, _, _| {
                black_box(&fb.pixels);
            });
            start.elapsed().as_nanos()
        };
        paint(false);
        let mut samples = [[0; 7]; 2];
        let [fresh, reused] = &mut samples;
        for (a, b) in fresh.iter_mut().zip(reused) {
            *a = paint(true);
            *b = paint(false);
        }
        for row in &mut samples {
            row.sort_unstable();
        }
        println!("XP 1920x1080 logical {n}x fresh_ns={} reused_ns={} samples=7", samples[0][3], samples[1][3]);
    }
}
