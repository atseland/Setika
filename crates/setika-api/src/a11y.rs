//! Universell utforming: beskrivelser av objekter og visninger i vanlig språk, opplest matematikk
//! og verktøyvalg fra en liste i stedet for med pekeren.

mod conic;
mod dynamics;
mod lists;
mod speech;

use crate::session::Pointed;
use crate::wire::{arguments, reply};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::Expr;
use setika_expr::Message;
use setika_expr::msg;
use setika_geo::{
    Construction, Definition, GeoObject, GeoValue, ObjectId, ObjectKind as Kind, Point2, SpaceValue,
};

use setika_expr::format::{Precision, number_text};

use crate::format::{decimal_text, tidy_coordinates};

use crate::render::grid;
use crate::{ObjectKind, ResultSign, Session, SliderDto, ToolResult, Viewport, object};
use setika_doc::Language;
use speech::{Spoken, speak, speak_answer, speak_conditions};

/// Flest elementer, nullpunkter eller objekter som ramses opp.
const LISTED: usize = 10;
/// Flest nullpunkter og ekstremalpunkter i en funksjonsbeskrivelse.
const FEATURES: usize = 4;
/// Flest objekter i en objektliste.
const OBJECTS: usize = 200;
/// Flest funksjoner som undersøkes numerisk i én visning.
const ANALYSED: usize = 20;

/// Et objekt slik objektlisten i en visning viser det.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct A11yObject {
    pub id: u64,
    pub kind: ObjectKind,
    pub name: String,
    /// Hva objektet er, i vanlig språk.
    pub description: String,
    pub color: String,
    /// Kan flyttes med piltastene.
    pub movable: bool,
    /// Koordinatene til et punkt, i planet eller rommet.
    pub position: Option<Vec<f64>>,
    pub slider: Option<SliderDto>,
}

/// Innholdet i en visning for skjermleser og tastatur.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct A11yView {
    /// Kort oppsummering av hele visningen.
    pub summary: String,
    /// Avstanden mellom rutelinjene; ett steg med piltastene.
    pub step: [f64; 2],
    pub objects: Vec<A11yObject>,
}

fn noun(kind: Kind, slider: bool, lang: Language) -> &'static str {
    let t = |nb, nn, en| lang.pick(nb, nn, en);
    match kind {
        Kind::Point | Kind::Point3 => t("Punkt", "Punkt", "Point"),
        Kind::Line | Kind::Line3 => t("Linje", "Linje", "Line"),
        Kind::Segment | Kind::Segment3 => t("Linjestykke", "Linjestykke", "Segment"),
        Kind::Ray => t("Stråle", "Stråle", "Ray"),
        Kind::Circle | Kind::Circle3 => t("Sirkel", "Sirkel", "Circle"),
        Kind::Polygon | Kind::Polygon3 => t("Mangekant", "Mangekant", "Polygon"),
        Kind::Vector | Kind::Vector3 => t("Vektor", "Vektor", "Vector"),
        Kind::Number if slider => t("Glider", "Glidar", "Slider"),
        Kind::Number => t("Tallet", "Talet", "Number"),
        Kind::Angle => t("Vinkel", "Vinkel", "Angle"),
        Kind::Function => t("Funksjonen", "Funksjonen", "Function"),
        Kind::Equation => t("Likningen", "Likninga", "Equation"),
        Kind::Inequality => t("Ulikheten", "Ulikskapen", "Inequality"),
        Kind::Curve | Kind::Curve3 => t("Kurven", "Kurva", "Curve"),
        Kind::List => t("Listen", "Lista", "List"),
        Kind::Text => t("Teksten", "Teksten", "Text"),
        Kind::Plane => t("Planet", "Planet", "Plane"),
        Kind::Sphere => t("Kulen", "Kula", "Sphere"),
        Kind::Solid => t("Romfiguren", "Romfiguren", "Solid"),
        Kind::Surface => t("Flaten", "Flata", "Surface"),
        Kind::Conic => t("Kjeglesnittet", "Kjeglesnittet", "Conic"),
        Kind::Matrix => t("Matrisen", "Matrisa", "Matrix"),
        Kind::Locus => t("Det geometriske stedet", "Den geometriske staden", "Locus"),
        Kind::Arc => t("Sirkelbuen", "Sirkelbogen", "Arc"),
        Kind::Sector => t("Sektoren", "Sektoren", "Sector"),
    }
}

fn number(value: f64, lang: Language) -> String {
    lang.number(&decimal_text(value))
}

/// Tallet til en glider, som i raden og under glideren (`sliderText.ts`): 12 gjeldende siffer, uten
/// flyttallstøy. Dokumentets avrunding gjelder svar, ikke tallet eleven har skrevet (#128).
fn slider_number(value: f64, lang: Language) -> String {
    lang.number(&number_text(value, Precision::Significant(12)))
}

/// Verdier funnet numerisk sies med to desimaler.
fn short(value: f64, lang: Language) -> String {
    lang.number(&number_text(value, Precision::Decimals(2)))
}

fn point(p: Point2, lang: Language) -> String {
    let [x, y] = tidy_coordinates([p.x, p.y]);
    lang.tuple(&[number(x, lang), number(y, lang)])
}

fn point3(p: setika_space::Point3, lang: Language) -> String {
    let [x, y, z] = tidy_coordinates([p.x, p.y, p.z]);
    lang.tuple(&[number(x, lang), number(y, lang), number(z, lang)])
}

/// Koordinatene til punktet eller vektoren `o` selv, der små tall eleven skrev, beholdes.
fn own<const N: usize>(o: &GeoObject, parts: [f64; N], lang: Language) -> String {
    lang.tuple(&object::coordinates(o, parts).map(|v| number(v, lang)))
}

/// Uttrykket til høyre for navnet i en definisjon.
fn body(expr: &Expr) -> &Expr {
    match expr {
        Expr::Assign { pieces, .. } => &pieces[0].value,
        e => e,
    }
}

fn names(c: &Construction, ids: &[ObjectId], lang: Language) -> Option<String> {
    let found: Option<Vec<String>> =
        ids.iter().map(|id| c.get(*id).map(|o| o.name.clone())).collect();
    found.map(|n| lang.series(&n))
}

fn definition(c: &Construction, o: &GeoObject, lang: Language) -> String {
    c.definition_expr(o.id).map_or_else(|_| o.name.clone(), |e| speak(body(&e), lang))
}

/// Nullpunkter, toppunkter og bunnpunkter i utsnittet.
fn features(c: &Construction, o: &GeoObject, range: (f64, f64), lang: Language) -> String {
    let Ok(Expr::Assign { params: Some(params), .. }) = c.definition_expr(o.id) else {
        return String::new();
    };
    let [variable] = params.as_slice() else { return String::new() };
    let Some(found) = c.graph_features(o.id, Some(range)) else { return String::new() };
    let (from, to) = range;
    let in_view = |x: f64| x >= from && x <= to;
    let mut out = String::new();
    let zeros: Vec<f64> = found.zeros.iter().copied().filter(|x| in_view(*x)).collect();
    if !found.zeros_complete {
        out.push_str(&format!(
            "; {}",
            lang.pick(
                "mange nullpunkter i utsnittet",
                "mange nullpunkt i utsnittet",
                "many zeros in view"
            )
        ));
    } else if !zeros.is_empty() && zeros.len() <= FEATURES {
        let found: Vec<String> = zeros.iter().map(|x| short(*x, lang)).collect();
        let word = if found.len() == 1 {
            lang.pick("nullpunkt", "nullpunkt", "zero")
        } else {
            lang.pick("nullpunkter", "nullpunkt", "zeros")
        };
        out.push_str(&format!(
            "; {word} {} {variable} {} {}",
            lang.pick("ved", "ved", "at"),
            lang.pick("lik", "lik", "equal to"),
            lang.series(&found)
        ));
    } else if zeros.len() > FEATURES {
        out.push_str(&format!(
            "; {} {}",
            zeros.len(),
            lang.pick("nullpunkter i utsnittet", "nullpunkt i utsnittet", "zeros in view")
        ));
    }
    let turning: Vec<_> = found.turning.iter().filter(|t| in_view(t.at.x)).collect();
    if !found.turning_complete {
        out.push_str(&format!(
            "; {}",
            lang.pick(
                "mange topp- og bunnpunkter i utsnittet",
                "mange topp- og botnpunkt i utsnittet",
                "many turning points in view"
            )
        ));
    } else if turning.len() <= FEATURES {
        for t in turning {
            let word = if t.maximum {
                lang.pick("toppunkt", "toppunkt", "maximum")
            } else {
                lang.pick("bunnpunkt", "botnpunkt", "minimum")
            };
            let at = lang.tuple(&[short(t.at.x, lang), short(t.at.y, lang)]);
            out.push_str(&format!("; {word} {} {at}", lang.pick("i", "i", "at")));
        }
    }
    out
}

/// Objektet i vanlig språk. Med `range` beskrives også grafens nullpunkter og topp- og bunnpunkter.
fn describe(c: &Construction, o: &GeoObject, range: Option<(f64, f64)>, lang: Language) -> String {
    // Spor og dynamisk farge sies etter beskrivelsen.
    describe_value(c, o, range, lang) + &dynamics::suffix(o, lang)
}

fn describe_value(
    c: &Construction,
    o: &GeoObject,
    range: Option<(f64, f64)>,
    lang: Language,
) -> String {
    let t = |nb, nn, en| lang.pick(nb, nn, en);
    let name = &o.name;
    let head = format!("{} {name}", noun(o.shown_kind(), o.slider.is_some(), lang));
    let at = t("i", "i", "at");
    let from = t("fra", "frå", "from");
    let to = t("til", "til", "to");
    let parents = |wanted: bool| {
        let ids = o.definition.object_parents();
        (wanted && ids.len() == 2).then(|| names(c, &ids, lang)).flatten()
    };
    if let Some(said) = lists::describe(c, o, range, lang) {
        return said;
    }
    match &o.value {
        GeoValue::Undefined => {
            format!("{head}, {}", t("ikke definert", "ikkje definert", "undefined"))
        }
        GeoValue::Point(p) => format!("{head} {at} {}", own(o, [p.x, p.y], lang)),
        GeoValue::Number(v) => {
            let equals = lang.equals();
            match o.slider {
                Some(s) => format!(
                    "{head} {equals} {}, {from} {} {to} {}",
                    slider_number(*v, lang),
                    slider_number(s.min, lang),
                    slider_number(s.max, lang)
                ),
                None => format!("{head} {equals} {}", number(*v, lang)),
            }
        }
        GeoValue::Angle(a) => format!(
            "{head} {} {} {}",
            t("er", "er", "is"),
            short(a.radians.to_degrees(), lang),
            t("grader", "grader", "degrees")
        ),
        GeoValue::Segment { start, end } => {
            let ends = match (&o.definition, o.definition.object_parents().as_slice()) {
                (Definition::Segment { .. }, [a, b]) => c
                    .get(*a)
                    .zip(c.get(*b))
                    .map(|(a, b)| format!("{from} {} {to} {}", a.name, b.name)),
                _ => None,
            }
            .unwrap_or_else(|| {
                format!("{from} {} {to} {}", point(*start, lang), point(*end, lang))
            });
            format!(
                "{head} {ends}, {} {}",
                t("lengde", "lengd", "length"),
                short(start.distance(*end), lang)
            )
        }
        GeoValue::Line(_) => {
            let shown = object::decimal_value(o)
                .and_then(|v| c.parse(&v.text).ok())
                .map(|e| speak(&e, lang))
                .unwrap_or_else(|| definition(c, o, lang));
            match parents(matches!(o.definition, Definition::LineThrough { .. })) {
                Some(through) => {
                    format!("{head}: {shown}, {} {through}", t("gjennom", "gjennom", "through"))
                }
                None => format!("{head}: {shown}"),
            }
        }
        GeoValue::Ray { origin, dir } => format!(
            "{head} {from} {} {} {}",
            point(*origin, lang),
            t("i retning", "i retning", "in direction"),
            lang.tuple(&[short(dir.x, lang), short(dir.y, lang)])
        ),
        GeoValue::Vector { start, end } => format!(
            "{head} {} {}, {from} {}",
            lang.equals(),
            own(o, [end.x - start.x, end.y - start.y], lang),
            point(*start, lang)
        ),
        GeoValue::Circle { center, radius } => format!(
            "{head} {} {} {} radius {}",
            t("med sentrum", "med sentrum", "with centre"),
            point(*center, lang),
            t("og", "og", "and"),
            short(*radius, lang)
        ),
        GeoValue::Matrix(_) => {
            let said = match o.effective_expr() {
                Some(e) => speak(body(e), lang),
                None => definition(c, o, lang),
            };
            format!("{head}: {said}")
        }
        GeoValue::Polygon(points) => {
            let mut corners: Vec<String> =
                points.iter().take(LISTED).map(|p| point(*p, lang)).collect();
            if points.len() > LISTED {
                corners.push("…".to_owned());
            }
            let mut said = format!(
                "{head} {} {} {}: {}",
                t("med", "med", "with"),
                points.len(),
                t("hjørner", "hjørne", "corners"),
                corners.join(", "),
            );
            // En mangekant som krysser seg selv har ikke noe areal.
            if let Some(area) = setika_geo::geom::polygon_area(points) {
                said.push_str(&format!("; {} {}", t("areal", "areal", "area"), short(area, lang)));
            }
            said
        }
        GeoValue::Function => {
            let spoken = c.definition_expr(o.id).map_or_else(|_| name.clone(), |e| speak(&e, lang));
            let mut out = format!("{} {spoken}", noun(o.shown_kind(), false, lang));
            if let Some(range) = range {
                out.push_str(&features(c, o, range, lang));
            }
            out
        }
        GeoValue::List(_) => {
            let expr = c.definition_expr(o.id).ok();
            let spoken = match expr.as_ref().map(body) {
                Some(Expr::List(items)) if items.len() > LISTED => {
                    let shown = Expr::List(items[..LISTED].to_vec());
                    format!(
                        "{}, {} {} {}",
                        speak(&shown, lang),
                        t("og", "og", "and"),
                        items.len() - LISTED,
                        t("til", "til", "more")
                    )
                }
                _ => definition(c, o, lang),
            };
            format!("{head}: {spoken}")
        }
        GeoValue::Text(text) => format!("{head}: {}", crate::templates::render(c, text)),
        GeoValue::Implicit | GeoValue::Curve { .. } => {
            format!("{head}: {}", definition(c, o, lang))
        }
        GeoValue::Conic(shape) => conic::describe(c, o, shape, lang),
        GeoValue::Locus(lines) => dynamics::locus(c, o, &head, lines, lang),
        GeoValue::Arc(arc) => dynamics::arc(&head, arc, lang),
        GeoValue::Space(value) => match value {
            SpaceValue::Point(p) => format!("{head} {at} {}", own(o, [p.x, p.y, p.z], lang)),
            SpaceValue::Sphere(s) => format!(
                "{head} {} {} {} radius {}",
                t("med sentrum", "med sentrum", "with centre"),
                point3(s.center, lang),
                t("og", "og", "and"),
                short(s.radius, lang)
            ),
            SpaceValue::Solid(s) => {
                format!("{head}, {} {}", t("volum", "volum", "volume"), short(s.volume(), lang))
            }
            _ => format!("{head}: {}", definition(c, o, lang)),
        },
    }
}

/// Et punkt på objektet, brukt når et verktøy får objektet fra listen.
fn anchor(c: &Construction, o: &GeoObject, vp: (f64, f64, f64, f64)) -> Point2 {
    let (xmin, xmax, ymin, ymax) = vp;
    let middle = Point2::new(f64::midpoint(xmin, xmax), f64::midpoint(ymin, ymax));
    let between =
        |a: Point2, b: Point2| Point2::new(f64::midpoint(a.x, b.x), f64::midpoint(a.y, b.y));
    match &o.value {
        GeoValue::Point(p) => *p,
        GeoValue::Segment { start, end } | GeoValue::Vector { start, end } => between(*start, *end),
        GeoValue::Line(l) => l.origin,
        GeoValue::Ray { origin, dir } => *origin + *dir,
        GeoValue::Circle { center, radius } => Point2::new(center.x + radius, center.y),
        GeoValue::Conic(conic) => conic.point_at(0.0).unwrap_or(middle),
        GeoValue::Arc(arc) => arc.at(0.5),
        GeoValue::Locus(lines) => {
            lines.first().and_then(|l| l.get(l.len() / 2)).copied().unwrap_or(middle)
        }
        GeoValue::Polygon(p) if p.len() > 1 => between(p[0], p[1]),
        GeoValue::Angle(a) => a.arc.map_or(middle, |arc| arc.vertex),
        GeoValue::Function => (0..=8)
            .filter_map(|i| {
                // Midten først, så utover.
                let step = f64::from((i + 1) / 2) * if i % 2 == 0 { -1.0 } else { 1.0 };
                let x = middle.x + step * (xmax - xmin) / 10.0;
                let y = c.eval_function(o.id, &[x])?;
                y.is_finite().then(|| Point2::new(x, y))
            })
            .find(|p| p.y >= ymin && p.y <= ymax)
            .unwrap_or(middle),
        GeoValue::Implicit | GeoValue::Curve { .. } => {
            let view =
                setika_num::Viewport { xmin, xmax, ymin, ymax, px_width: 400.0, px_height: 300.0 };
            let curves = c.curves(o.id, &view);
            curves
                .first()
                .and_then(|line| line.get(line.len() / 2))
                .map_or(middle, |&(x, y)| Point2::new(x, y))
        }
        _ => middle,
    }
}

// Hvor mange tolkekontekster opplesingen har bygget (bare i tester).
#[cfg(test)]
thread_local! {
    static CONTEXTS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

impl Session {
    /// Uttrykk skrevet som tekst, lest opp. Tekst som ikke kan tolkes, gis tilbake uendret.
    pub fn a11y_speech(&self, texts: &[String], lang: Language) -> Vec<String> {
        self.a11y_speech_as(texts, &[], lang)
    }

    /// Som [`Session::a11y_speech`]. `approximate[i]` sier at raden viser `texts[i]` som et
    /// avrundet svar (tegnet `≈`): «x = 0.682» leses «x er omtrent lik 0.682», og et tall uten
    /// likhet får «er omtrent lik» foran. Tallet er det som vises. Utelatte flagg er `false`.
    pub fn a11y_speech_as(
        &self,
        texts: &[String],
        approximate: &[bool],
        lang: Language,
    ) -> Vec<String> {
        // Tolkekonteksten koster like mye som antall objekter; den bygges én gang for alle tekstene,
        // ikke én gang per tekst (E116: 9500 tekster i en fil med 5000 objekter tok 22–28 s, og
        // motoren svarte ikke på noe annet så lenge).
        let c = &self.surface.construction;
        let context = || {
            #[cfg(test)]
            CONTEXTS.with(|n| n.set(n.get() + 1));
            std::sync::Arc::new(c.parse_context())
        };
        let base = std::cell::OnceCell::new();
        let parse = |t: &str| c.parse_over(base.get_or_init(context), t).ok();
        let say = |text: &str| {
            speak_conditions(text, lang, &parse)
                .or_else(|| parse(text).map(|expr| speak(&expr, lang)))
                // Svar med «∨», «når» og «k ∈ ℤ».
                .or_else(|| speak_answer(text, lang, &parse))
                .unwrap_or_else(|| text.to_owned())
        };
        texts
            .iter()
            .enumerate()
            .map(|(i, text)| {
                if !approximate.get(i).copied().unwrap_or(false) || text.contains('≈') {
                    return say(text);
                }
                match speech::as_approximate(text).and_then(|t| speak_answer(&t, lang, &parse)) {
                    Some(said) => said,
                    None => format!("{} {}", speech::approximately(lang), say(text)),
                }
            })
            .collect()
    }

    /// CAS-rad `row` (fra 1) lest opp når eleven går til den med piltastene: inntastingen og svaret.
    /// `texts` er svaret slik det leses etter Enter (første linje og ekstra `≈`-linjer), og
    /// `signs[i]` tegnet raden viser foran `texts[i]`. Et `=`-svar settes sammen med «er lik», et
    /// `≈`-svar sier selv «er omtrent lik», og etter en pil kommer svaret etter et kolon. Et svar
    /// som bare gjentar inntastingen (en definisjon eller likning), leses én gang. Uten svar leses
    /// inntastingen alene.
    pub fn a11y_row(
        &self,
        row: usize,
        input: &str,
        texts: &[String],
        signs: &[ResultSign],
        lang: Language,
    ) -> String {
        let typed = match self.parse_input(row, input) {
            Some((expr, refs)) => speech::speak_input(&expr, refs, lang),
            None => input.to_owned(),
        };
        let approximate: Vec<bool> = signs.iter().map(|s| *s == ResultSign::Approx).collect();
        let said = self.a11y_speech_as(texts, &approximate, lang);
        let Some((first, rest)) = said.split_first() else { return typed };
        let mut out = match signs.first() {
            _ if *first == typed => typed,
            Some(ResultSign::Equals) => {
                let equals = Spoken::equals(lang);
                format!("{typed}, {equals} {first}")
            }
            Some(ResultSign::Approx) => format!("{typed}, {first}"),
            _ => format!("{typed}: {first}"),
        };
        for line in rest {
            out = format!("{out}, {line}");
        }
        out
    }

    /// Beskrivelser av bestemte objekter, f.eks. de et verktøy nettopp laget.
    pub fn a11y_describe(&self, ids: &[u64], lang: Language) -> Vec<String> {
        let _format = self.format_scope();
        let c = &self.surface.construction;
        ids.iter()
            .filter_map(|id| c.get(ObjectId(*id)))
            .map(|o| describe(c, o, None, lang))
            .collect()
    }

    /// Innholdet i en visning: `graphics` eller `graphics3d`.
    pub fn a11y_view(&self, view: &str, vp: &Viewport, lang: Language) -> A11yView {
        let t = |nb, nn, en| lang.pick(nb, nn, en);
        let _format = self.format_scope();
        let c = &self.surface.construction;
        let space = view == "graphics3d";
        let flat = grid::drawable(vp);
        let range = (flat && !space).then_some((vp.xmin, vp.xmax));
        let mut analysed = 0;
        // Bare det som spilles av i konstruksjonsforklaringen.
        let hidden = self.step_hidden();
        // Gliderne en rad eier (G1) har skjulte navn; eleven hører navnet raden bruker.
        let display = crate::cas::rows::Display::of(c);
        let objects: Vec<A11yObject> = c
            .objects()
            .filter(|o| !hidden.contains(&o.id))
            .filter(|o| o.style.visible || o.slider.is_some())
            .filter(|o| match o.kind {
                Kind::Number => o.slider.is_some(),
                Kind::Point | Kind::Text | Kind::List => true,
                kind => space == kind_in_space(kind),
            })
            .take(OBJECTS)
            .map(|o| A11yObject {
                id: o.id.0,
                kind: object::kind(o),
                name: display.name(&o.name).to_owned(),
                description: {
                    analysed += usize::from(o.kind == Kind::Function);
                    display.text(&describe(c, o, range.filter(|_| analysed <= ANALYSED), lang))
                },
                color: o.style.color.clone(),
                movable: o.slider.is_none()
                    && (c.is_movable(o.id) || (!o.style.look.fixed && c.is_free_point3(o.id))),
                position: match &o.value {
                    GeoValue::Point(p) => Some(vec![p.x, p.y]),
                    GeoValue::Space(SpaceValue::Point(p)) => Some(vec![p.x, p.y, p.z]),
                    _ => None,
                },
                slider: o.slider.and_then(|s| {
                    let value = o.value.as_number()?;
                    Some(SliderDto { value, min: s.min, max: s.max, step: s.step })
                }),
            })
            .collect();
        let count = match objects.len() {
            0 => t("Ingen objekter", "Ingen objekt", "No objects").to_owned(),
            1 => t("1 objekt", "1 objekt", "1 object").to_owned(),
            n => format!("{n} {}", t("objekter", "objekt", "objects")),
        };
        let mut listed: Vec<String> = c
            .objects()
            .filter(|o| objects.iter().any(|found| found.id == o.id.0))
            .take(LISTED)
            .map(|o| {
                format!(
                    "{} {}",
                    noun(o.shown_kind(), o.slider.is_some(), lang),
                    display.name(&o.name)
                )
            })
            .collect();
        if objects.len() > LISTED {
            listed.push("…".to_owned());
        }
        let content =
            if listed.is_empty() { count } else { format!("{count}: {}", listed.join(", ")) };
        let summary = if space {
            format!("{}. {content}.", t("3D-visningen", "3D-visinga", "The 3D view"))
        } else if flat {
            format!(
                "{} x {} {} {} {} {} y {} {} {} {}. {content}.",
                t("Grafikkfeltet viser", "Grafikkfeltet viser", "The graphics view shows"),
                t("fra", "frå", "from"),
                short(vp.xmin, lang),
                t("til", "til", "to"),
                short(vp.xmax, lang),
                t("og", "og", "and"),
                t("fra", "frå", "from"),
                short(vp.ymin, lang),
                t("til", "til", "to"),
                short(vp.ymax, lang),
            )
        } else {
            format!("{content}.")
        };
        let step = if flat { grid::spacing(vp) } else { [1.0, 1.0] };
        A11yView { summary, step, objects }
    }

    /// Gi et verktøy objektet `id`, som om det ble klikket på. Det gir samme rad som et klikk.
    pub fn a11y_tool_pick(&mut self, tool: &str, id: u64, vp: &Viewport) -> ToolResult {
        let id = ObjectId(id);
        let pointed = self.surface.construction.get(id).map(|o| Pointed::Object {
            id,
            at: anchor(&self.surface.construction, o, (vp.xmin, vp.xmax, vp.ymin, vp.ymax)),
        });
        let units_per_px = (vp.xmax - vp.xmin) / vp.width_px;
        self.pick_in(tool, pointed, Some([vp.xmin, vp.xmax]), units_per_px)
    }
}

fn kind_in_space(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Point3
            | Kind::Vector3
            | Kind::Line3
            | Kind::Segment3
            | Kind::Plane
            | Kind::Sphere
            | Kind::Circle3
            | Kind::Polygon3
            | Kind::Solid
            | Kind::Surface
            | Kind::Curve3
    )
}

#[derive(Deserialize)]
struct Speech {
    texts: Vec<String>,
    language: Language,
    /// Hvilke av tekstene raden viser som avrundet svar (`≈`).
    #[serde(default)]
    approximate: Vec<bool>,
}

#[derive(Deserialize)]
struct Describe {
    ids: Vec<u64>,
    language: Language,
}

#[derive(Deserialize)]
struct Look {
    view: String,
    viewport: Viewport,
    language: Language,
}

#[derive(Deserialize)]
struct Reading {
    row: usize,
    input: String,
    texts: Vec<String>,
    signs: Vec<ResultSign>,
    language: Language,
}

#[derive(Deserialize)]
struct Pick {
    tool: String,
    id: u64,
    viewport: Viewport,
}

/// Er kommandoen en av modulens?
pub(crate) fn rpc(session: &mut Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "a11y_speech" => {
            let a: Speech = arguments(args)?;
            reply::<Vec<String>>(session.a11y_speech_as(&a.texts, &a.approximate, a.language))
        }
        "a11y_row" => {
            let a: Reading = arguments(args)?;
            reply::<String>(session.a11y_row(a.row, &a.input, &a.texts, &a.signs, a.language))
        }
        "a11y_describe" => {
            let a: Describe = arguments(args)?;
            reply::<Vec<String>>(session.a11y_describe(&a.ids, a.language))
        }
        "a11y_view" => {
            let a: Look = arguments(args)?;
            reply::<A11yView>(session.a11y_view(&a.view, &a.viewport, a.language))
        }
        "a11y_tool_pick" => {
            let a: Pick = arguments(args)?;
            reply::<ToolResult>(session.a11y_tool_pick(&a.tool, a.id, &a.viewport))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::eval;

    const VIEW: Viewport = Viewport {
        xmin: -6.0,
        xmax: 6.0,
        ymin: -4.0,
        ymax: 4.0,
        width_px: 720.0,
        height_px: 480.0,
    };

    /// Opplesningen av mange tekster tolker dem over én kontekst, ikke én per tekst: tiden skal
    /// ikke vokse med antall objekter ganger antall tekster (E116). Testen sammenligner samme
    /// tekster i en liten og en 16 ganger så stor konstruksjon, så maskinens fart går ut. Last på
    /// maskinen gjør en kjøring tregere, aldri raskere, så hver størrelse måles flere ganger, om
    /// hverandre, og den raskeste gjelder (#145).
    #[test]
    fn speech_for_many_texts_does_not_grow_with_the_objects_for_each_text() {
        let texts: Vec<String> = (0..400).map(|i| format!("x^2 + {i}")).collect();
        // Punktene legges i fila direkte; å skrive dem inn ett for ett tar minutter i debug.
        let mut sample = Session::new();
        eval(&mut sample, "A = (1, 2)");
        let mut document = sample.to_document().expect("dokument");
        let point = document.tasks[0].plane.objects[0].clone();
        let mut with = |objects: usize| {
            document.tasks[0].plane.objects = (0..objects)
                .map(|k| {
                    let mut record = point.clone();
                    record.name = format!("P_{k}");
                    record.definition = format!("P_{k} = ({k}, 1)");
                    let tool = record.tool_definition.as_mut().expect("verktøy");
                    tool["order"] = serde_json::json!(k + 1);
                    tool["args"] = serde_json::json!([k.to_string(), "1"]);
                    record
                })
                .collect();
            let mut s = Session::new();
            s.load_document(&document).expect("lasting");
            assert_eq!(s.objects().len(), objects);
            s
        };
        // Tolkekonteksten koster like mye som antall objekter. Den skal bygges én gang for alle
        // tekstene, ikke én gang per tekst; arbeidet telles, så testen tåler last (#180).
        for s in [with(100), with(1600)] {
            CONTEXTS.with(|n| n.set(0));
            let said = s.a11y_speech(&texts, Language::Nb);
            assert_eq!(said.len(), texts.len());
            assert_eq!(CONTEXTS.with(std::cell::Cell::get), 1, "{} objekter", s.objects().len());
        }
    }

    #[test]
    fn named_equations_are_read_with_their_name_once() {
        let s = session(&[]);
        let texts = ["k: x = 1".to_owned(), "u: y < 2".to_owned()];
        assert_eq!(s.a11y_speech(&texts, Language::Nb), ["k: x er lik 1", "u: y er mindre enn 2"]);
    }

    fn session(lines: &[&str]) -> Session {
        let mut s = Session::new();
        for line in lines {
            eval(&mut s, line);
        }
        s
    }

    fn described(s: &Session, name: &str, language: Language) -> String {
        s.a11y_view("graphics", &VIEW, language)
            .objects
            .into_iter()
            .find(|o| o.name == name)
            .unwrap()
            .description
    }

    #[test]
    fn beskriver_punkt_funksjon_og_utsnitt() {
        let s = session(&["A = (2, 3)", "f(x) = x^3 - 3x"]);
        assert_eq!(described(&s, "A", Language::Nb), "Punkt A i (2, 3)");
        assert_eq!(
            described(&s, "f", Language::Nb),
            "Funksjonen f av x er lik x i tredje minus 3 x; nullpunkter ved x lik minus 1.73, 0 \
             og 1.73; toppunkt i (minus 1, 2); bunnpunkt i (1, minus 2)"
        );
        let view = s.a11y_view("graphics", &VIEW, Language::Nb);
        assert!(
            view.summary.starts_with(
                "Grafikkfeltet viser x fra minus 6 til 6 og y fra minus 4 til 4. 2 objekter"
            ),
            "{}",
            view.summary
        );
        assert_eq!(view.step, [2.0, 2.0]);
        assert_eq!(described(&s, "A", Language::En), "Point A at (2, 3)");
    }

    #[test]
    fn sier_fra_nar_nullpunktene_ikke_kan_telles() {
        let s = session(&["f(x) = sin(1000000x)"]);
        let said = described(&s, "f", Language::Nb);
        assert!(said.contains("; mange nullpunkter i utsnittet"), "{said}");
    }

    #[test]
    fn beskriver_konstruksjoner_og_glidere() {
        let s = session(&[
            "A = (0, 0)",
            "B = (3, 4)",
            "s = Linjestykke(A, B)",
            "c = Sirkel(A, 2)",
            "a = 2",
        ]);
        assert_eq!(described(&s, "s", Language::Nb), "Linjestykke s fra A til B, lengde 5");
        assert_eq!(described(&s, "c", Language::Nn), "Sirkel c med sentrum (0, 0) og radius 2");
        let slider = s.a11y_view("graphics", &VIEW, Language::Nb);
        let a = slider.objects.iter().find(|o| o.name == "a").unwrap();
        assert!(a.slider.is_some(), "{a:?}");
    }

    /// Skjermleseren får tallet raden viser, ikke et avrundet (#128).
    #[test]
    fn glideren_leses_med_verdien_i_raden() {
        let s = session(&["a = 1.23456", "b = -0.000125"]);
        assert_eq!(described(&s, "a", Language::Nb), "Glider a er lik 1.23456, fra minus 5 til 5");
        assert!(described(&s, "b", Language::Nb).starts_with("Glider b er lik minus 0.000125, "));
    }

    #[test]
    fn frie_punkter_kan_flyttes_ogsa_i_rommet() {
        let s = session(&["P = (1, 1, 0)", "A = (0, 0)"]);
        let view = s.a11y_view("graphics3d", &VIEW, Language::Nb);
        assert!(view.objects.iter().all(|o| o.movable), "{:?}", view.objects);
    }

    #[test]
    fn verktoy_kan_fa_objekter_fra_listen() {
        let mut s = session(&["A = (0, 0)", "B = (3, 4)"]);
        let ids: Vec<u64> = s.objects().iter().map(|o| o.id).collect();
        s.a11y_tool_pick("segment", ids[0], &VIEW);
        let made = s.a11y_tool_pick("segment", ids[1], &VIEW);
        assert_eq!(made.created.len(), 1);
        assert!(s.a11y_describe(&made.created, Language::Nb)[0].contains("fra A til B"));
    }

    #[test]
    fn leser_opp_tekst_og_lar_resten_sta() {
        let s = Session::new();
        let said = s.a11y_speech(&["x^2".to_owned(), "((".to_owned()], Language::Nb);
        assert_eq!(said, ["x i andre", "(("]);
    }
}
