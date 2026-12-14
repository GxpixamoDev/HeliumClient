//! Draw WorldEdit CUI selections from the server's published block coordinates.
use mod_api::{WorldDepth, WorldLine};
use std::collections::BTreeMap;

pub const CHANNEL: &str = "worldedit:cui";
type Point = [f64; 3];
const COLOR: u32 = 0xffbda7ff;
const MAX_LINES: usize = 2048;

#[derive(Clone, Copy)]
enum Shape {
    Cuboid,
    Polygon,
    Cylinder,
    Ellipsoid,
    Polyhedron,
}
#[derive(Default)]
struct Region {
    shape: Option<Shape>,
    points: BTreeMap<usize, Point>,
    bounds: Option<[f64; 2]>,
    center: Option<Point>,
    radii: Option<Point>,
    faces: Vec<Vec<usize>>,
}
#[derive(Default)]
pub struct Selections {
    primary: Region,
    regions: BTreeMap<String, Region>,
    active: Option<String>,
    dirty: bool,
    lines: Vec<WorldLine>,
}

fn coordinate(s: &str) -> Option<f64> {
    s.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && n.abs() <= 30_000_000.)
}
fn point(x: &str, y: &str, z: &str) -> Option<Point> {
    Some([coordinate(x)?, coordinate(y)?, coordinate(z)?])
}

impl Region {
    fn update(&mut self, kind: &str, args: &[&str]) -> Option<()> {
        match (kind, args) {
            ("p", [id, x, y, z, ..]) | ("p2", [id, x, z, y, ..]) => {
                let id = id.parse::<usize>().ok().filter(|i| *i < 256)?;
                let pos = if kind == "p2" {
                    point(x, "0", z)?
                } else {
                    point(x, y, z)?
                };
                self.points.insert(id, pos);
            }
            ("mm", [lo, hi]) => self.bounds = Some([coordinate(lo)?, coordinate(hi)?]),
            ("e", ["0", x, y, z]) => self.center = Some(point(x, y, z)?),
            ("e", ["1", x, y, z]) => self.radii = Some(point(x, y, z)?.map(f64::abs)),
            ("cyl", [x, y, z, rx, rz]) => {
                let center = point(x, y, z)?;
                let radii = [coordinate(rx)?.abs(), 0., coordinate(rz)?.abs()];
                self.center = Some(center);
                self.radii = Some(radii);
            }
            ("poly", vertices) if (3..=99).contains(&vertices.len()) && self.faces.len() < 256 => {
                let face = vertices
                    .iter()
                    .map(|n| n.parse().ok().filter(|i| *i < 256))
                    .collect::<Option<Vec<usize>>>()?;
                self.faces.push(face);
            }
            _ => return None,
        }
        Some(())
    }

    fn edges(&self, lines: &mut Vec<WorldLine>) {
        let mut line = |a: Point, b: Point| {
            if lines.len() < MAX_LINES && a != b {
                lines.push(WorldLine::new(a, b, COLOR, 1.5, WorldDepth::Tested));
            }
        };
        match self.shape {
            Some(Shape::Cuboid) => {
                let Some(a) = self.points.get(&0) else {
                    return;
                };
                let b = self.points.get(&1).unwrap_or(a);
                let lo = std::array::from_fn::<_, 3, _>(|i| a[i].min(b[i]));
                let hi = std::array::from_fn::<_, 3, _>(|i| a[i].max(b[i]) + 1.);
                let corner = |bits: usize| {
                    std::array::from_fn(|i| if bits & (1 << i) == 0 { lo[i] } else { hi[i] })
                };
                for bits in 0..8 {
                    for axis in 0..3 {
                        if bits & (1 << axis) == 0 {
                            line(corner(bits), corner(bits | (1 << axis)));
                        }
                    }
                }
            }
            Some(Shape::Polygon) => {
                let Some([low, high]) = self.bounds else {
                    return;
                };
                let at = |p: Point, y: f64| [p[0] + 0.5, y, p[2] + 0.5];
                let points: Vec<_> = self.points.values().copied().collect();
                for (i, &a) in points.iter().enumerate() {
                    let b = points[(i + 1) % points.len()];
                    line(at(a, low), at(a, high + 1.));
                    line(at(a, low), at(b, low));
                    line(at(a, high + 1.), at(b, high + 1.));
                }
            }
            Some(shape @ (Shape::Cylinder | Shape::Ellipsoid)) => {
                let (Some(center), Some(radii)) = (self.center, self.radii) else {
                    return;
                };
                let c = center.map(|x| x + 0.5);
                let circle = |axes: [usize; 2], base: Point, i: usize| {
                    let (s, cs) = (i as f64 * std::f64::consts::TAU / 48.).sin_cos();
                    let mut p = base;
                    p[axes[0]] += radii[axes[0]] * cs;
                    p[axes[1]] += radii[axes[1]] * s;
                    p
                };
                match shape {
                    Shape::Cylinder => {
                        let [lo, hi] = self.bounds.unwrap_or([center[1], center[1]]);
                        for i in 0..48 {
                            let ring = |y, i| circle([0, 2], [c[0], y, c[2]], i);
                            line(ring(lo, i), ring(lo, i + 1));
                            line(ring(hi + 1., i), ring(hi + 1., i + 1));
                            if i % 12 == 0 {
                                line(ring(lo, i), ring(hi + 1., i));
                            }
                        }
                    }
                    _ => {
                        for axes in [[0, 1], [0, 2], [1, 2]] {
                            for i in 0..48 {
                                line(circle(axes, c, i), circle(axes, c, i + 1));
                            }
                        }
                    }
                }
            }
            Some(Shape::Polyhedron) => {
                for face in &self.faces {
                    for (idx, a) in face.iter().enumerate() {
                        if let (Some(p), Some(q)) = (
                            self.points.get(a),
                            self.points.get(&face[(idx + 1) % face.len()]),
                        ) {
                            line(p.map(|x| x + 0.5), q.map(|x| x + 0.5));
                        }
                    }
                }
            }
            None => {}
        }
    }
}

impl Selections {
    pub fn receive(&mut self, data: &[u8]) {
        if data.len() > 4096 {
            return;
        }
        let Ok(text) = std::str::from_utf8(data) else {
            return;
        };
        let mut fields = text.split('|');
        let Some(first) = fields.next() else {
            return;
        };
        let multi = first.starts_with('+');
        let kind = first.trim_start_matches('+');
        let args: Vec<_> = fields.take(100).collect();
        if kind == "s" {
            let shape = match args.first().copied() {
                Some("cuboid") => Some(Shape::Cuboid),
                Some("polygon2d") => Some(Shape::Polygon),
                Some("cylinder") => Some(Shape::Cylinder),
                Some("ellipsoid") => Some(Shape::Ellipsoid),
                Some("polyhedron") => Some(Shape::Polyhedron),
                _ => None,
            };
            let region = Region {
                shape,
                ..Default::default()
            };
            if !multi {
                self.primary = region;
            } else if let Some(id) = args.get(1).filter(|id| {
                id.len() == 36 && id.bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
            }) {
                if shape.is_none() {
                    self.regions.remove(*id);
                    self.active = None;
                } else if self.regions.len() < 32 || self.regions.contains_key(*id) {
                    self.regions.insert((*id).into(), region);
                    self.active = Some((*id).into());
                }
            } else if shape.is_none() {
                self.regions.clear();
                self.active = None;
            }
            self.dirty = true;
        } else {
            let region = if multi {
                self.active.as_ref().and_then(|id| self.regions.get_mut(id))
            } else {
                Some(&mut self.primary)
            };
            if let Some(region) = region {
                self.dirty |= region.update(kind, &args).is_some();
            }
        }
    }
    pub fn lines(&mut self) -> &[WorldLine] {
        if self.dirty {
            self.lines.clear();
            self.primary.edges(&mut self.lines);
            for region in self.regions.values() {
                if self.lines.len() >= MAX_LINES {
                    break;
                }
                region.edges(&mut self.lines);
            }
            self.dirty = false;
        }
        &self.lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helium_worldedit_draws_each_selection_shape_and_resets_between_shapes() {
        let mut state = Selections::default();
        for (messages, count) in [
            (
                &[
                    "s|polygon2d",
                    "mm|5|10",
                    "p2|0|0|0|0",
                    "p2|1|4|0|0",
                    "p2|2|2|4|0",
                ][..],
                9,
            ),
            (&["s|ellipsoid", "e|0|10|20|30", "e|1|4|5|6"][..], 144),
            (&["s|cylinder", "cyl|10|20|30|4|5", "mm|16|28"][..], 100),
            (
                &[
                    "s|polyhedron",
                    "p|0|0|0|0|0",
                    "p|1|2|0|0|0",
                    "p|2|1|2|0|0",
                    "poly|0|1|2",
                ][..],
                3,
            ),
        ] {
            for packet in messages {
                state.receive(packet.as_bytes());
            }
            assert_eq!(state.lines().len(), count);
        }
        state.receive(b"+s|cuboid|00000000-0000-0000-0000-000000000001");
        state.receive(b"+p|0|10|10|10|1");
        assert_eq!(state.lines().len(), 15);
        state.receive(b"+s|");
        assert_eq!(state.lines().len(), 3);
    }

    #[test]
    fn helium_worldedit_cuboids_include_the_far_block_and_selections_ignore_invalid_points() {
        let mut s = Selections::default();
        for packet in ["s|cuboid", "p|0|3|0|4|1", "p|1|0|2|1|36", "p|1|NaN|2|1|0"] {
            s.receive(packet.as_bytes());
        }
        let mut lines = Vec::new();
        s.primary.edges(&mut lines);
        assert_eq!(lines.len(), 12);
        assert!(lines.iter().any(|l| l.to == [4., 3., 5.]));
        s.receive(b"s|");
        lines.clear();
        s.primary.edges(&mut lines);
        assert!(lines.is_empty());
    }
}
