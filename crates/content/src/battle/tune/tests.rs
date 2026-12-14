use super::*;

const FILE: &str = "\
(
    id: \"t\",
    enemies: [
        // The road.
        (template: \"brigand\", pos: (1, 2), id: \"road\"),
        (template: \"archer\", level: Some(2), pos: (3, 4)), // \"a (comment)\"
        // The fort.
        (
            template: \"brigand\",
            pos: (5, 6),
        ),
    ],
    seed: 1,
)
";

fn text() -> BattleText {
    BattleText::parse("t.ron", "t", FILE).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn as_authored_it_is_the_file_itself() {
    assert_eq!(out(&text()), FILE);
    for path in crate::bundle::files_in(super::super::BATTLES_DIR) {
        let source = crate::bundle::file(path).unwrap_or_default();
        let parsed = BattleText::parse(path, "", &source).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(out(&parsed), source, "{path}");
        assert!(!parsed.entries().is_empty(), "{path}");
    }
}

#[test]
fn reads_each_entry() {
    let t = text();
    let entries = t.entries();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[1].template.as_deref(), Some("archer"));
    assert_eq!(entries[1].level, Some(2));
    assert_eq!(entries[2].pos, (5, 6));
    // An `id` names it.
    assert!(!entries[0].unnamed);
    assert!(entries[1].unnamed && entries[2].unnamed);
}

#[test]
fn a_changed_field_is_rewritten_in_place_and_a_new_one_added() {
    let mut t = text();
    t.foes[1].level = Some(4);
    t.foes[0].level = Some(3);
    t.foes[2].pos = (7, 8);
    let out = out(&t);
    assert!(
        out.contains("(template: \"archer\", level: Some(4), pos: (3, 4)), // \"a (comment)\""),
        "{out}"
    );
    assert!(
        out.contains("(template: \"brigand\", pos: (1, 2), id: \"road\", level: Some(3)),"),
        "{out}"
    );
    assert!(
        out.contains("            pos: (7, 8),\n        ),"),
        "{out}"
    );
}

#[test]
fn a_loadout_and_a_template_are_written_as_the_format_has_them() {
    let mut t = text();
    t.foes[1].template = Some("brigand".to_owned());
    t.foes[1].loadout = Some(LoadoutDef {
        weapons: vec![ItemId::new("steel_axe")],
        armour: Some(ItemId::new("chain_mail")),
        accessory: None,
    });
    assert!(out(&t).contains(
        "(template: \"brigand\", level: Some(2), pos: (3, 4), loadout: \
         Some((weapons: [\"steel_axe\"], armour: Some(\"chain_mail\")))),"
    ));
}

#[test]
fn a_copy_follows_its_original_and_a_removed_entry_takes_its_line() {
    let mut t = text();
    let mut copy = t.foes[1].clone();
    copy.copy = true;
    copy.pos = (3, 5);
    t.foes.insert(2, copy);
    t.foes.remove(0);
    let out = out(&t);
    assert!(!out.contains("\"road\""), "{out}");
    // The original keeps the comment after it; the copy is its text alone.
    assert!(
        out.contains(
            "(template: \"archer\", level: Some(2), pos: (3, 4)), // \"a (comment)\"\n        \
             (template: \"archer\", level: Some(2), pos: (3, 5)),\n        \
             // The fort."
        ),
        "{out}"
    );
    let reparsed = BattleText::parse("t.ron", "t", &out).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reparsed.foes.len(), 3);
}

#[test]
fn a_removed_entry_leaves_the_comment_above_it() {
    let mut t = text();
    t.foes.remove(2);
    let out = out(&t);
    assert!(!out.contains("(5, 6)"), "{out}");
    assert!(out.contains("        // The fort.\n    ],"), "{out}");
}

#[test]
fn with_every_entry_removed_the_list_is_empty() {
    let mut t = text();
    t.foes.clear();
    let out = out(&t);
    let reparsed = BattleText::parse("t.ron", "t", &out).unwrap_or_else(|e| panic!("{e}\n{out}"));
    assert!(reparsed.foes.is_empty(), "{out}");
    assert!(out.contains("seed: 1"));
}

#[test]
fn a_copy_gets_its_own_line_not_the_comment_above_its_original() {
    let mut t = text();
    let mut copy = t.foes[2].clone();
    copy.copy = true;
    t.foes.push(copy);
    let out = out(&t);
    assert_eq!(out.matches("// The fort.").count(), 1, "{out}");
    assert!(
        out.contains("        ),\n        (\n            template"),
        "{out}"
    );
}

#[test]
fn the_first_entry_moved_later_gets_a_line_of_its_own() {
    let mut t = text();
    t.foes.swap(0, 1);
    let out = out(&t);
    let reparsed = BattleText::parse("t.ron", "t", &out).unwrap_or_else(|e| panic!("{e}\n{out}"));
    let positions: Vec<_> = reparsed.entries().iter().map(|e| e.pos).collect();
    // Moved, not copied: still three, the first two swapped.
    assert_eq!(positions, [(3, 4), (1, 2), (5, 6)], "{out}");
    assert_eq!(reparsed.entries()[1].template.as_deref(), Some("brigand"));
}

#[test]
fn a_copy_on_a_one_line_list_stays_on_the_line() {
    let source =
        "(\n    enemies: [(template: \"a\", pos: (1, 1)), (template: \"b\", pos: (2, 2))],\n)\n";
    let mut t = BattleText::parse("t.ron", "t", source).unwrap_or_else(|e| panic!("{e}"));
    let mut copy = t.foes[1].clone();
    copy.copy = true;
    copy.pos = (3, 3);
    t.foes.push(copy);
    assert_eq!(
        out(&t),
        "(\n    enemies: [(template: \"a\", pos: (1, 1)), (template: \"b\", pos: (2, 2)), \
         (template: \"b\", pos: (3, 3))],\n)\n"
    );
}

/// `t`'s text, the test failing if a write is refused.
fn out(t: &BattleText) -> String {
    t.text().unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_refused_edit_is_an_error_and_nothing_is_written() {
    let mut t = text();
    t.foes[0].level = Some(5);
    // Not one RON value: the file refuses it, and the level with it.
    t.foes[1].template = Some("arch\"er".to_owned());
    let error = t.written().err().unwrap_or_else(|| panic!("written"));
    assert!(error.to_string().contains("t.ron"), "{error}");
    assert!(error.to_string().contains("can't be written"), "{error}");
}

#[test]
fn a_copy_and_a_removal_in_one_apply_and_the_inverse_restores_the_bytes() {
    let mut t = text();
    let mut copy = t.foes[2].clone();
    copy.copy = true;
    copy.pos = (5, 7);
    t.foes.push(copy);
    t.foes.remove(1);
    t.foes[0].level = Some(3);
    let written = t.written().unwrap_or_else(|e| panic!("{e}"));
    let reparsed = BattleText::parse("t.ron", "t", &written.text).unwrap_or_else(|e| panic!("{e}"));
    let positions: Vec<_> = reparsed.entries().iter().map(|e| e.pos).collect();
    assert_eq!(positions, [(1, 2), (5, 6), (5, 7)], "{}", written.text);
    assert_eq!(reparsed.entries()[0].level, Some(3));
    let undone = ron_text::apply(&written.text, &written.inverse).unwrap_or_else(|e| panic!("{e}"));
    let back = BattleText::parse("t.ron", "t", &undone.text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.entries(), text().entries());
}

#[test]
fn field_edits_alone_undo_to_the_same_bytes() {
    let mut t = text();
    t.foes[1].level = Some(4);
    t.foes[2].pos = (7, 8);
    let written = t.written().unwrap_or_else(|e| panic!("{e}"));
    let undone = ron_text::apply(&written.text, &written.inverse).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(undone.text, FILE);
}

#[test]
fn only_what_changed_is_an_edit() {
    let mut t = text();
    assert_eq!(t.edits().unwrap_or_else(|e| panic!("{e}")), []);
    t.foes[1].level = Some(4);
    let path = Pointer::parse("/enemies/1/level").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        t.edits().unwrap_or_else(|e| panic!("{e}")),
        [Edit::replace(path, "Some(4)")]
    );
}
