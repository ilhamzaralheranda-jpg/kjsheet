//! Opening on cached results (0.23.0): stale values stand, volatile and uncached
//! formulas refresh with their dependents, the graph builds lazily, and the first
//! edit — including a line edit before the graph exists — is correct.

use super::*;

fn cached(at: &str, formula: &str, value: Value) -> (CellRef, Cell) {
    (c(at), Cell { value, ..Cell::formula(Formula::new(formula)) })
}

fn book(cells: &[(CellRef, Cell)]) -> Workbook {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    for (at, cell) in cells {
        sh.cells.set(*at, cell.clone());
    }
    wb
}

fn val(wb: &Workbook, at: &str) -> Value {
    wb.sheet(0).unwrap().value(c(at))
}

#[test]
fn stale_cached_values_stand_and_the_graph_is_lazy_until_the_first_edit() {
    // B1's cached 99 is stale (A1 is 2); opening must not "fix" it.
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(2.0))),
        cached("B1", "=A1*10", Value::Number(99.0)),
        cached("C1", "=B1+1", Value::Number(100.0)),
    ]);
    let mut calc = Calc::new();
    assert_eq!(calc.open_cached(&mut wb), 0, "nothing evaluated");
    assert!(calc.calc_pending());
    assert_eq!(val(&wb, "B1"), Value::Number(99.0));
    assert_eq!(val(&wb, "C1"), Value::Number(100.0));

    // The first edit builds the graph and recalculates the dependents correctly.
    wb.sheet_mut(0).unwrap().set_value(c("A1"), Value::Number(3.0));
    calc.cells_changed(&mut wb, &[(0, c("A1"))]);
    assert!(!calc.calc_pending());
    assert_eq!(val(&wb, "B1"), Value::Number(30.0));
    assert_eq!(val(&wb, "C1"), Value::Number(31.0));
}

#[test]
fn volatile_formulas_and_their_dependents_refresh_on_open() {
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(2.0))),
        cached("B1", "=NOW()", Value::Number(1.0)),
        cached("C1", "=B1+1", Value::Number(2.0)),
        // Not a dependent of the volatile cell: its stale cached value stands.
        cached("D1", "=A1*10", Value::Number(99.0)),
    ]);
    let mut calc = Calc::new();
    calc.fixed_now = Some(45_000.5);
    calc.open_cached(&mut wb);
    assert!(!calc.calc_pending(), "seeds forced the graph build");
    assert_eq!(val(&wb, "B1"), Value::Number(45_000.5));
    assert_eq!(val(&wb, "C1"), Value::Number(45_001.5));
    assert_eq!(val(&wb, "D1"), Value::Number(99.0), "unrelated stale cache stands");
}

#[test]
fn volatile_through_a_defined_name_and_indirect_refresh_on_open() {
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(7.0))),
        cached("B1", "=Stamp", Value::Number(1.0)),
        cached("C1", "=B1+1", Value::Number(2.0)),
        cached("D1", "=INDIRECT(\"A1\")", Value::Number(1.0)),
        cached("E1", "=RAND()", Value::Number(5.0)),
        cached("F1", "=E1+1", Value::Number(6.0)),
    ]);
    wb.names_mut().push(gridcraft_model::DefinedName {
        name: "Stamp".into(),
        scope: None,
        formula: "NOW()".into(),
        comment: String::new(),
        hidden: false,
    });
    let mut calc = Calc::new();
    calc.fixed_now = Some(45_000.0);
    calc.open_cached(&mut wb);
    assert_eq!(val(&wb, "B1"), Value::Number(45_000.0));
    assert_eq!(val(&wb, "C1"), Value::Number(45_001.0));
    assert_eq!(val(&wb, "D1"), Value::Number(7.0));
    let rand = val(&wb, "E1").as_f64().unwrap();
    assert!((0.0..1.0).contains(&rand), "RAND refreshed: {rand}");
    assert_eq!(val(&wb, "F1"), Value::Number(rand + 1.0));
}

#[test]
fn formulas_without_a_cached_result_are_calculated_on_open() {
    // As a library writes them: formula, no value. The dependent's cached value is
    // stale too and must follow; an unrelated stale cache stands.
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(4.0))),
        (c("B1"), Cell::formula(Formula::new("=A1*3"))),
        cached("C1", "=B1+1", Value::Number(1.0)),
        cached("D1", "=A1*10", Value::Number(99.0)),
    ]);
    let mut calc = Calc::new();
    calc.open_cached(&mut wb);
    assert_eq!(val(&wb, "B1"), Value::Number(12.0));
    assert_eq!(val(&wb, "C1"), Value::Number(13.0));
    assert_eq!(val(&wb, "D1"), Value::Number(99.0));
}

#[test]
fn a_line_edit_before_the_graph_exists_marks_a_full_recalculation_due() {
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(1.0))),
        (c("A2"), Cell::value(Value::Number(2.0))),
        cached("B1", "=SUM(A1:A2)", Value::Number(3.0)),
    ]);
    let mut calc = Calc::new();
    calc.open_cached(&mut wb);
    assert!(calc.calc_pending());
    assert!(calc.line_edit_seeds(0, gridcraft_core::RangeRef::new(c("A2"), c("XFD2"))).is_empty());
    // Row 2 deleted: the command rewrote B1's reference; the graph could not seed it.
    calc.lines_edited(0, true, 1, 1, false);
    assert!(calc.calc_recalc_due());
    wb.sheet_mut(0).unwrap().cells.set(c("B1"), cached("B1", "=SUM(A1:A1)", Value::Number(3.0)).1);
    calc.cells_changed(&mut wb, &[]);
    assert!(!calc.calc_recalc_due());
    assert!(!calc.calc_pending());
    assert_eq!(val(&wb, "B1"), Value::Number(1.0), "not the stale 3");
}

#[test]
fn ensure_built_on_a_clone_installs_without_touching_values() {
    let mut wb = book(&[(c("A1"), Cell::value(Value::Number(2.0))), cached("B1", "=A1*10", Value::Number(99.0))]);
    let mut calc = Calc::new();
    calc.open_cached(&mut wb);
    let mut background = calc.clone();
    assert!(background.ensure_built(&wb));
    assert!(!background.ensure_built(&wb), "already built");
    assert_eq!(val(&wb, "B1"), Value::Number(99.0), "building the graph changes no value");
    // The built clone knows the dependents the pending one does not.
    let mut deps = Vec::new();
    background.graph.dependents(0, c("A1"), &mut deps);
    assert_eq!(deps, [(0, c("B1"))]);
}

#[test]
fn saved_unavailable_results_are_captured_for_the_first_edit() {
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(2.0))),
        cached("B1", "=INDEX([1]Output!$K$4:$K$99,A1)", Value::Number(40.0)),
        cached("C1", "=B1+A1", Value::Number(42.0)),
    ]);
    let mut calc = Calc::new();
    calc.open_cached(&mut wb);
    assert_eq!(val(&wb, "C1"), Value::Number(42.0));
    wb.sheet_mut(0).unwrap().set_value(c("A1"), Value::Number(4.0));
    calc.cells_changed(&mut wb, &[(0, c("A1"))]);
    assert_eq!(val(&wb, "B1"), Value::Number(40.0), "saved result, not an unavailable error");
    assert_eq!(val(&wb, "C1"), Value::Number(44.0));
}

#[test]
fn legacy_arrays_and_contested_dynamic_arrays_lay_out_on_open() {
    // Legacy array C1:D1: only the anchor is a stored cell, so opening evaluates
    // it to lay the range out again.
    let mut legacy = Formula::new("=$A$1*2");
    legacy.array = Some(gridcraft_core::RangeRef::parse("C1:D1").unwrap());
    let mut wb = book(&[
        (c("A1"), Cell::value(Value::Number(7.0))),
        (c("C1"), Cell { value: Value::Number(14.0), ..Cell::formula(legacy) }),
    ]);
    Calc::new().open_cached(&mut wb);
    assert_eq!(val(&wb, "D1"), Value::Number(14.0));

    // C2's array already fills C2:I2; F1's wants F2:G2 and was cached as #VALUE!
    // (the file cannot hold #SPILL!). Opening decides it is #SPILL! again and
    // C2 keeps its area.
    let mut winner = Formula::new("=SEQUENCE(1,7)");
    winner.dynamic = true;
    let mut loser = Formula::new("=SEQUENCE(5,2)");
    loser.dynamic = true;
    let mut wb = book(&[
        (c("C2"), Cell { value: Value::Number(1.0), ..Cell::formula(winner) }),
        (c("F1"), Cell { value: Value::Error(CellError::Value), ..Cell::formula(loser) }),
    ]);
    // As the reader leaves it: the winner's spill range, but no spilled values.
    wb.sheet_mut(0).unwrap().spill_ranges.insert(c("C2"), gridcraft_core::RangeRef::parse("C2:I2").unwrap());
    Calc::new().open_cached(&mut wb);
    assert_eq!(val(&wb, "F1"), Value::Error(CellError::Spill));
    assert_eq!((val(&wb, "C2"), val(&wb, "G2"), val(&wb, "I2")), (Value::Number(1.0), Value::Number(5.0), Value::Number(7.0)));
}
