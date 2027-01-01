// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! The About dialog: which build this is, and every third-party component with its licence. A
//! native `<dialog>`, which the browser gives Escape, focus and a backdrop; each component is a
//! `<details>`, one line until opened. Filled the first time it is asked for, and through
//! `textContent`, so an author's `<address>` stays text.

use quill_core::{APP_NAME, build_info, third_party};
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlDialogElement, HtmlElement};

use crate::element;

pub fn show(document: &Document) -> Result<(), JsValue> {
    let list: HtmlElement = element(document, "about-list")?;
    if list.child_element_count() == 0 {
        let build: HtmlElement = element(document, "about-build")?;
        build.set_text_content(Some(&format!(
            "{APP_NAME} {}\nMIT licence, built from the components below, each under its own.",
            build_info::DESCRIPTION
        )));
        for component in third_party::components() {
            let row = document.create_element("details")?;
            let summary = document.create_element("summary")?;
            summary.set_text_content(Some(&format!(
                "{} — {}",
                component.title(),
                component.licence
            )));
            let text = document.create_element("pre")?;
            text.set_text_content(Some(&component.text()));
            row.append_with_node_2(&summary, &text)?;
            list.append_child(&row)?;
        }
    }
    element::<HtmlDialogElement>(document, "about")?.show_modal()
}
