//! De nummererte CAS-radene: `$n`-referanser, definisjoner som senere rader ser, og raden vist i
//! grafikken som et objekt i konstruksjonen. Hver fil eier ett ansvar, og `//!`-linjen
//! øverst i filen sier hvilket.

pub(crate) mod above;
mod alone;
pub(crate) mod auto_names;
mod calculate;
mod carried;
pub(crate) mod circle;
mod comparison;
pub(crate) mod compute;
mod conditions;
mod corners;
mod curve_points;
mod domain;
mod exact_input;
mod exact_plane;
mod exact_space;
mod field;
mod figure_answer;
mod figure_exact;
mod figure_fallback;
mod figure_notes;
mod figure_numbers;
mod figure_refs;
mod figure_trial;
pub(crate) mod form;
mod give_rows;
mod groups;
pub(crate) mod locals;
mod measure;
mod memo;
mod missing_names;
mod object_rows;
mod origin;
pub(crate) mod parameter_line;
mod parse;
mod point_rows;
mod present;
mod reading;
mod references;
mod removal;
mod reuse;
mod row;
mod row_points;
mod row_sliders;
mod run;
mod slider_answer;
mod slider_values;
pub(crate) mod source;
mod start;
mod surface;
mod sync;
mod written_form;

pub(crate) use above::{Above, graphics_source_seen, locals_for};
pub(crate) use alone::{Alone, Question, alone};
pub(crate) use curve_points::{
    curve_point, follow_ranges, is_curve_function, place_slider, slider_ranges,
};
pub(crate) use exact_input::{as_read, defined, exact_input};
use exact_space::{Degenerate, degenerate_sphere};
pub(crate) use exact_space::{exact_equation, exact_space_circle, exact_space_line};
pub(crate) use field::{
    RowNumber, definition_error, field_number, row_definition, row_number, write_last_argument,
    written_definition,
};
pub(crate) use figure_answer::{
    exact_angle, exact_size, measured_angle, name_is_approximate, name_value,
};
pub(crate) use figure_exact::{exact_measure, exact_polygon_area};
pub(crate) use give_rows::{
    follow_definitions, give_own_row, give_rows, give_rows_above, give_rows_replacing,
    shown_definitions,
};
pub(crate) use groups::{Groups, add_missing_solutions, companion_number, companions};
pub(crate) use locals::{Locals, locals_after};
pub(crate) use measure::{
    built_on_decimals, built_on_long_numbers, decimal_equation, decimal_form, exact_line,
    exact_tangent, found_numerically, is_point_or_vector, measured, plane_exact_value, plane_point,
};
#[cfg(test)]
pub(crate) use memo::evaluate_fresh;
pub(crate) use memo::{Memo, Stamp};
pub(crate) use object_rows::{
    adopt, defined_below, defined_name, defined_names, give_up_name, give_way, mark_written,
    relocate_rows, rename_rows, value_of, write_definition,
};
pub(crate) use origin::{carried_decimals, from_decimals};
pub(crate) use parse::{edit_latex, parse_input, parse_row};
pub(crate) use point_rows::{Dragged, follow_points};
pub(crate) use references::{copy_outputs, rewrite, unchanged_with_gone};
pub(crate) use removal::{Removal, removal, remove_rows};
pub(crate) use reuse::{cell_like, changed_since, reads_cells, with_descendants};
pub(crate) use row::{Row, RowError, RowSlider};
pub(crate) use row_sliders::{
    Display, drop_unused_sliders, make_sliders, slider_rows, undefined_in, use_values_text,
};
pub(crate) use run::readable;
pub(crate) use source::{
    follows_text, graphics_source, graphics_source_over, graphics_sources, same_command,
};
pub(crate) use start::Start;
pub(crate) use surface::fits_surface;
#[cfg(test)]
pub(crate) use sync::REDEFINED;
pub(crate) use sync::{
    answers_by_figure, drawable, drawn_kinds, drop_hidden, drop_undrawn, set_shown, show_all,
    show_on_enter, sync, sync_references, sync_removed, sync_rewritten, sync_solutions,
    sync_waiting, waiting, waits_for_solutions, withdraw,
};
