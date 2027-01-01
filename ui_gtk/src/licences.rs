// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! Every third-party licence, built only when somebody asks for one (`doc/third-party.md`).
//!
//! libadwaita draws each Legal section of the About dialog in a `GtkLabel` as the page opens, and
//! in grind three hundred sections took the window down. So the page holds one section, an index,
//! with a link to a dialog whose `GtkTextView` shows the texts. That view holds a constant, never
//! the document.

use std::fmt::Write as _;

use adw::prelude::*;
use gtk::glib;
use libadwaita as adw;
use libadwaita::gtk;
use quill_core::third_party;

/// The link on the Legal page, answered by `activate-link`.
const URI: &str = "quill:third-party";

/// Put the index on `about`'s Legal page, with a link to the texts.
pub fn add_to(about: &adw::AboutDialog) {
    let mut index = String::new();
    for component in third_party::components() {
        let _ = writeln!(index, "{}  ({})", component.title(), component.licence);
    }
    let markup = format!(
        "<a href=\"{URI}\">Show every licence text</a>\n\n{}",
        glib::markup_escape_text(&index)
    );
    about.add_legal_section(
        "Third-Party Components",
        None,
        gtk::License::Custom,
        Some(&markup),
    );
    about.connect_activate_link(|about, uri| {
        let ours = uri == URI;
        if ours {
            show(about);
        }
        ours
    });
}

fn show(about: &adw::AboutDialog) {
    let view = gtk::TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .monospace(true)
        .wrap_mode(gtk::WrapMode::WordChar)
        .top_margin(12)
        .bottom_margin(12)
        .left_margin(12)
        .right_margin(12)
        .build();
    view.buffer().set_text(&third_party::notices());
    let scrolled = gtk::ScrolledWindow::builder().child(&view).build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&adw::HeaderBar::new());
    toolbar.set_content(Some(&scrolled));
    adw::Dialog::builder()
        .title("Third-Party Licences")
        .content_width(700)
        .content_height(600)
        .child(&toolbar)
        .build()
        .present(Some(about));
}
