//! Grafer `y = f(x)`, kurver og områder: numerikken kommer fra `setika-num`.

mod answer;
mod carry;
mod curves;
mod factors;
mod features;
mod frame;
mod implicit;
mod intersect;
mod line;
mod moved;
pub(crate) mod reach;
mod roots;
mod source;
mod terms;

pub(crate) use answer::{Answer, Notes, SharedSearches, Unshared};
pub(crate) use carry::{carries, point_at, project, span};
pub use curves::{GraphEnd, Outline};
pub(crate) use curves::{distance, ends, graph_point, nearest_x, outlines};
pub(crate) use factors::{SPACE, difference_of, leaves_solutions_undrawn, parts};
pub use features::{GraphFeatures, Turning};
pub(crate) use features::{
    features, intersection_answer, intersections, limited_search, needs_engine, uses_view,
    y_intercept,
};
pub use frame::GraphFrame;
pub(crate) use frame::curve_points;
pub(crate) use implicit::{point_at_x as implicit_point_at_x, point_near as implicit_point};
pub(crate) use intersect::{
    LINE_DEPTH, argument_id, exact_conic_equation, exact_equation, given_point, replace_symbol,
    replace_y,
};
pub(crate) use line::{exact_direction, line_coefficients};
pub(crate) use moved::exact_image;
pub(crate) use roots::{
    coincide, definition, definitions, extremum_points, graph_first, knot_kind, overlap,
    root_points, roots, turning, zero_stretch,
};
pub(crate) use source::{can_meet, is_graph, is_implicit, meets_graphs};
pub(crate) use terms::is_sequence;

#[cfg(test)]
mod tests {
    use crate::Construction;

    #[test]
    fn points_sharing_a_search_follow_the_graph() {
        let mut c = Construction::new();
        for text in ["a = 1", "f(x) = x^2 - a", "N = Nullpunkt(f)"] {
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
        }
        let a = c.find("a").expect("a");
        let roots = |c: &Construction| -> Vec<f64> {
            let mut x: Vec<f64> =
                c.objects().filter_map(|o| o.value.as_point().map(|p| p.x)).collect();
            x.sort_by(f64::total_cmp);
            x
        };
        assert_eq!(roots(&c).len(), 2);
        // Innenfor gliderens grenser.
        for value in [4.0, 5.0] {
            c.set_number(a, value).expect("glider");
            let found = roots(&c);
            assert!((found[0] + value.sqrt()).abs() < 1e-6, "{found:?}");
            assert!((found[1] - value.sqrt()).abs() < 1e-6, "{found:?}");
        }
    }
}
