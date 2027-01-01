// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! What must hold for **every** document and every sequence of edits, tried on random ones: the
//! two promises the method rests on (`doc/architecture.md`) — undo is complete, and an untouched
//! save returns the bytes read. A failure prints the smallest case that still fails; turn it into
//! a unit test beside the code, which is why no regression file is kept.

use proptest::prelude::*;
use quill_core::{App, Delete, Position};

/// Text with everything that has gone wrong in an editor: both line endings, a lone carriage
/// return, a combining mark, a wide character, an emoji of several scalars.
fn text() -> impl Strategy<Value = String> {
    let piece = prop::sample::select(vec![
        "a",
        "word",
        " ",
        "\t",
        "\n",
        "\r\n",
        "\r",
        "e\u{301}",
        "漢",
        "👩‍👩‍👧",
        "\u{feff}",
    ]);
    prop::collection::vec(piece, 0..24).prop_map(|pieces| pieces.concat())
}

#[derive(Clone, Debug)]
enum Step {
    Type(String),
    Insert(String),
    Delete(Delete),
    Caret(u64, u64, bool),
    SelectAll,
    Cut,
    Undo,
    Redo,
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        text().prop_map(Step::Type),
        text().prop_map(Step::Insert),
        prop::sample::select(vec![
            Delete::Backward,
            Delete::Forward,
            Delete::WordBackward,
            Delete::WordForward,
        ])
        .prop_map(Step::Delete),
        (0..8u64, 0..12u64, any::<bool>()).prop_map(|(l, c, extend)| Step::Caret(l, c, extend)),
        Just(Step::SelectAll),
        Just(Step::Cut),
        Just(Step::Undo),
        Just(Step::Redo),
    ]
}

fn take(app: &App, step: Step) {
    match step {
        Step::Type(text) => app.type_text(&text),
        Step::Insert(text) => app.insert_text(&text),
        Step::Delete(kind) => {
            app.delete(kind);
        }
        Step::Caret(line, column, extend) => {
            app.set_caret(Position::new(line, column), extend);
        }
        Step::SelectAll => app.select_all(),
        Step::Cut => {
            app.cut();
        }
        Step::Undo => {
            app.undo();
        }
        Step::Redo => {
            app.redo();
        }
    }
}

fn content(app: &App) -> Vec<String> {
    app.lines(0, app.line_count())
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn an_untouched_save_returns_the_bytes_read(bom in any::<bool>(), text in text()) {
        let bytes = [if bom { "\u{feff}" } else { "" }, &text].concat().into_bytes();
        let app = App::new();
        app.open_bytes(Some("t.txt"), &bytes).unwrap();
        prop_assert_eq!(app.save_bytes(None), bytes);
    }

    #[test]
    fn undoing_everything_is_the_file_again_and_redoing_it_the_edits(
        start in text(),
        steps in prop::collection::vec(step(), 0..24),
    ) {
        let app = App::new();
        app.open_bytes(Some("t.txt"), start.as_bytes()).unwrap();
        let opened = content(&app);
        for step in steps {
            take(&app, step);
        }
        while app.redo() {}
        let edited = content(&app);
        while app.undo() {}
        prop_assert_eq!(content(&app), opened);
        prop_assert!(!app.is_dirty(), "undone to the saved state");
        prop_assert_eq!(app.save_bytes(None), start.into_bytes());
        while app.redo() {}
        prop_assert_eq!(content(&app), edited);
    }
}
