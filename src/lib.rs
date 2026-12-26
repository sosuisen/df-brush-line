//! A drawing function for sss-zine: a horizontal line that looks drawn with a brush.

use std::f64::consts::{FRAC_PI_2, PI};
use std::fmt::Write;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Invalid, Seed, export};

/// The values that the user gives for one brush line.
#[derive(Arguments)]
#[drawing_function(
    namespace = "sosuisen",
    name(en = "Brush line", ja = "筆の横線"),
    description(
        en = "Draws a horizontal line whose thickness changes like a brush stroke.",
        ja = "筆で書いたように太さが変わる横線を描きます。"
    ),
    plugin_version = 1
)]
pub struct BrushLine {
    #[field(
        label(en = "Thickness", ja = "太さ"),
        min = 5.0,
        max = 100.0,
        default = 50.0
    )]
    thickness: f64,
    #[field(
        label(en = "Thickness change", ja = "太さの変化"),
        min = 0.0,
        max = 100.0,
        default = 50.0
    )]
    variation: f64,
    #[field(
        label(en = "Change detail", ja = "変化の細かさ"),
        min = 2,
        max = 50,
        default = 8
    )]
    waves: i32,
    #[field(label(en = "Taper", ja = "入り抜き"), default = Taper::Both)]
    taper: Taper,
    #[field(label(en = "Color", ja = "色"), default = "000000")]
    color: Color,
    #[field(label(en = "Seed", ja = "シード"), default = 1)]
    seed: Seed,
}

#[derive(Clone, Copy, PartialEq, Eq, Choice)]
enum Taper {
    #[label(en = "Start", ja = "入り")]
    #[value("start")]
    Start,
    #[label(en = "End", ja = "抜き")]
    #[value("end")]
    End,
    #[label(en = "Both", ja = "両方")]
    #[value("both")]
    Both,
    #[label(en = "None", ja = "なし")]
    #[value("none")]
    None,
}

const WIDTH: f64 = 400.;
const HEIGHT: f64 = 40.;
const CENTER: f64 = HEIGHT / 2.;
const TAPER_LENGTH: f64 = WIDTH * 0.3;
const DEEPEST_DENT: f64 = 0.9;
const KNOT_SHIFT: f64 = 0.6;
const STEPS: i32 = 800;

impl Draw for BrushLine {
    fn draw(&self) -> Result<String, Invalid> {
        let path = outline(&self.sections());
        let color = self.color.hex();

        Ok(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}"><path d="{path}" fill="#{color}"/></svg>"##
        ))
    }
}

struct Section {
    x: f64,
    top: f64,
    bottom: f64,
}

impl BrushLine {
    fn sections(&self) -> Vec<Section> {
        let mut random = Random::new(self.seed.0);
        let upper = Edge::new(self.waves, &mut random);
        let lower = Edge::new(self.waves, &mut random);
        let depth = self.variation / 100. * DEEPEST_DENT;

        (0..=STEPS)
            .map(|step| {
                let x = WIDTH * (1. - (PI * f64::from(step) / f64::from(STEPS)).cos()) / 2.;
                let reach = self.half_thickness() * self.narrowing(x);
                Section {
                    x,
                    top: CENTER - reach * (1. - depth * upper.dent(x)),
                    bottom: CENTER + reach * (1. - depth * lower.dent(x)),
                }
            })
            .collect()
    }

    fn half_thickness(&self) -> f64 {
        HEIGHT * self.thickness / 100. / 2.
    }

    fn narrowing(&self, x: f64) -> f64 {
        let tapers_start = matches!(self.taper, Taper::Start | Taper::Both);
        let tapers_end = matches!(self.taper, Taper::End | Taper::Both);
        self.end_shape(x, tapers_start) * self.end_shape(WIDTH - x, tapers_end)
    }

    fn end_shape(&self, distance: f64, tapers: bool) -> f64 {
        if tapers {
            ((distance / TAPER_LENGTH).clamp(0., 1.) * FRAC_PI_2).sin()
        } else {
            let rest = 1. - (distance / self.half_thickness()).clamp(0., 1.);
            (1. - rest * rest).sqrt()
        }
    }
}

fn outline(sections: &[Section]) -> String {
    let top = sections.iter().map(|section| (section.x, section.top));
    let bottom = sections
        .iter()
        .rev()
        .map(|section| (section.x, section.bottom));
    let mut path = String::new();
    for (index, (x, y)) in top.chain(bottom).enumerate() {
        let command = if index == 0 { 'M' } else { 'L' };
        let _ = write!(path, "{command}{x:.2} {y:.2}");
    }
    path.push('Z');
    path
}

struct Knot {
    x: f64,
    dent: f64,
}

struct Edge(Vec<Knot>);

impl Edge {
    fn new(waves: i32, random: &mut Random) -> Self {
        let spacing = WIDTH / f64::from(waves);
        let knots = (0..=waves)
            .map(|index| {
                let shift = if index == 0 || index == waves {
                    0.
                } else {
                    KNOT_SHIFT * (random.next() - 0.5)
                };
                Knot {
                    x: spacing * (f64::from(index) + shift),
                    dent: random.next(),
                }
            })
            .collect();
        Self(knots)
    }

    fn dent(&self, x: f64) -> f64 {
        self.0
            .windows(2)
            .find(|pair| x <= pair[1].x)
            .map_or(0., |pair| {
                let progress = ((x - pair[0].x) / (pair[1].x - pair[0].x)).clamp(0., 1.);
                let eased = progress * progress * (3. - 2. * progress);
                pair[0].dent + (pair[1].dent - pair[0].dent) * eased
            })
    }
}

struct Random(u32);

impl Random {
    fn new(seed: u32) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        let mut mixed = self.0;
        mixed ^= mixed >> 16;
        mixed = mixed.wrapping_mul(0x85eb_ca6b);
        mixed ^= mixed >> 13;
        mixed = mixed.wrapping_mul(0xc2b2_ae35);
        mixed ^= mixed >> 16;
        f64::from(mixed) / f64::from(u32::MAX)
    }
}

export!(BrushLine);

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> BrushLine {
        BrushLine {
            thickness: 50.,
            variation: 50.,
            waves: 8,
            taper: Taper::Both,
            color: Color::parse("000000").unwrap(),
            seed: Seed(1),
        }
    }

    fn svg(line: &BrushLine) -> String {
        line.draw().ok().unwrap()
    }

    fn thickness_at(line: &BrushLine, x: f64) -> f64 {
        let section = line
            .sections()
            .into_iter()
            .find(|section| section.x >= x)
            .unwrap();
        section.bottom - section.top
    }

    // 線は、指定の色の1つの図形である。
    #[test]
    fn the_line_is_one_shape_with_the_given_color() {
        let svg = svg(&BrushLine {
            color: Color::parse("12ab34").unwrap(),
            ..line()
        });

        assert_eq!(svg.matches("<path").count(), 1);
        assert!(svg.contains(r##"fill="#12ab34""##));
    }

    // 同じ値からは、同じ絵ができる。
    #[test]
    fn the_same_values_give_the_same_picture() {
        assert_eq!(svg(&line()), svg(&line()));
    }

    // シードを変えると、絵が変わる。
    #[test]
    fn another_seed_gives_another_picture() {
        let other = BrushLine {
            seed: Seed(2),
            ..line()
        };

        assert_ne!(svg(&line()), svg(&other));
    }

    // 太さの変化が0なら、中ほどの太さは指定の太さで一定である。
    #[test]
    fn the_middle_has_the_given_thickness_without_variation() {
        let even = BrushLine {
            variation: 0.,
            ..line()
        };

        for x in [150., 200., 250.] {
            assert!((thickness_at(&even, x) - 20.).abs() < 1e-9);
        }
    }

    // 太さの変化があると、中ほどの太さが場所によって変わる。
    #[test]
    fn the_thickness_changes_along_the_line_with_variation() {
        let middle: Vec<f64> = line()
            .sections()
            .iter()
            .filter(|section| (TAPER_LENGTH..=WIDTH - TAPER_LENGTH).contains(&section.x))
            .map(|section| section.bottom - section.top)
            .collect();
        let thickest = middle.iter().copied().fold(f64::MIN, f64::max);
        let thinnest = middle.iter().copied().fold(f64::MAX, f64::min);

        assert!(thickest - thinnest > 2.);
    }

    // 入り抜きで選んだ側の端だけが、細くなる。
    #[test]
    fn only_the_chosen_ends_are_thin() {
        for (taper, thin_start, thin_end) in [
            (Taper::Start, true, false),
            (Taper::End, false, true),
            (Taper::Both, true, true),
            (Taper::None, false, false),
        ] {
            let line = BrushLine {
                variation: 0.,
                taper,
                ..line()
            };

            assert_eq!(thickness_at(&line, 20.) < 10., thin_start);
            assert_eq!(thickness_at(&line, WIDTH - 20.) < 10., thin_end);
        }
    }

    // 最小と最大の値をどう組み合わせても、線は途切れず、絵の枠に収まる。
    #[test]
    fn the_line_is_unbroken_and_inside_the_frame_at_all_limits() {
        for thickness in [5., 100.] {
            for variation in [0., 100.] {
                for waves in [2, 50] {
                    for taper in [Taper::Start, Taper::End, Taper::Both, Taper::None] {
                        for seed in [0, 1, u32::MAX] {
                            let sections = BrushLine {
                                thickness,
                                variation,
                                waves,
                                taper,
                                seed: Seed(seed),
                                ..line()
                            }
                            .sections();

                            assert!(sections.iter().all(|section| {
                                (0. ..=WIDTH).contains(&section.x)
                                    && (0. ..=HEIGHT).contains(&section.top)
                                    && (0. ..=HEIGHT).contains(&section.bottom)
                            }));
                            assert!(
                                sections[1..sections.len() - 1]
                                    .iter()
                                    .all(|section| section.top < section.bottom)
                            );
                        }
                    }
                }
            }
        }
    }
}
