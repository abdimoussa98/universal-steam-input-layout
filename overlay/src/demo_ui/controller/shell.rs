use super::*;

const COLUMNS: usize = 180;
const LIT: Color32 = Color32::from_rgb(41, 46, 56);
const SHADED: Color32 = Color32::from_rgb(24, 27, 34);
impl Diagram<'_> {
    fn outline(&self) -> Vec<egui::Pos2> {
        let at = |x, y| self.at(x, y);
        let mut outline = Vec::new();
        // Proportions and control centers follow the front-view hardware reference:
        // https://steamdb.info/static/img/blog/106/sc_front.webp
        // The shell is about 1.4 times as wide as it is tall (excluding shoulders).
        for [a, b, c, d] in [
            [[223., 145.], [270., 112.], [380., 115.], [500., 115.]],
            [[500., 115.], [620., 115.], [730., 112.], [777., 145.]],
            [[777., 145.], [821., 186.], [856., 355.], [874., 450.]],
            [[874., 450.], [896., 585.], [861., 651.], [798., 658.]],
            [[798., 658.], [751., 665.], [747., 590.], [718., 557.]],
            [[718., 557.], [706., 539.], [685., 538.], [670., 538.]],
            [[670., 538.], [570., 536.], [430., 536.], [330., 538.]],
            [[330., 538.], [315., 538.], [294., 539.], [282., 557.]],
            [[282., 557.], [253., 590.], [249., 665.], [202., 658.]],
            [[202., 658.], [139., 651.], [104., 585.], [126., 450.]],
            [[126., 450.], [144., 355.], [179., 186.], [223., 145.]],
        ] {
            for i in 0..20 {
                let t = i as f32 / 20.0;
                let u = 1.0 - t;
                outline.push(at(
                    u * u * u * a[0]
                        + 3.0 * u * u * t * b[0]
                        + 3.0 * u * t * t * c[0]
                        + t * t * t * d[0],
                    u * u * u * a[1]
                        + 3.0 * u * u * t * b[1]
                        + 3.0 * u * t * t * c[1]
                        + t * t * t * d[1],
                ));
            }
        }
        outline
    }
    pub(super) fn shell(&self) {
        let p = self.ui.painter();
        if self.app.session.engine.layout.controller == "neptune" {
            p.rect(
                self.box_at(500., 370., 900., 500.),
                45. * self.scale,
                SHELL,
                Stroke::new(1.0_f32, EDGE),
                egui::StrokeKind::Inside,
            );
            p.rect(
                self.box_at(500., 355., 270., 360.),
                12. * self.scale,
                WELL,
                Stroke::new(1.0_f32, EDGE),
                egui::StrokeKind::Inside,
            );
            return;
        }
        let outline = self.outline();
        p.add(egui::Shape::mesh(self.body(&outline)));
        p.add(egui::Shape::closed_line(
            outline,
            egui::Stroke::new(1.4_f32, EDGE),
        ));
    }
    /// Fill the shell in columns. Every vertical line crosses the outline once going in and once coming out,
    /// grips included, so columns keep the hollow underside that a fan of triangles would bridge.
    fn body(&self, outline: &[egui::Pos2]) -> egui::Mesh {
        let (top, height) = (self.at(0., 110.).y, 560. * self.scale);
        let shade = |y: f32| palette::mix(LIT, SHADED, (y - top) / height);
        let left = outline.iter().map(|p| p.x).fold(f32::MAX, f32::min);
        let right = outline.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        let mut mesh = egui::Mesh::default();
        for column in 0..=COLUMNS {
            let x = left + (right - left) * column as f32 / COLUMNS as f32;
            let (mut upper, mut lower) = (f32::MAX, f32::MIN);
            for index in 0..outline.len() {
                let (a, b) = (outline[index], outline[(index + 1) % outline.len()]);
                if a.x.min(b.x) <= x && x <= a.x.max(b.x) {
                    let share = (x - a.x) / (b.x - a.x);
                    let y = if share.is_finite() {
                        a.y + (b.y - a.y) * share
                    } else {
                        a.y
                    };
                    (upper, lower) = (upper.min(y), lower.max(y));
                }
            }
            mesh.colored_vertex(egui::pos2(x, upper), shade(upper));
            mesh.colored_vertex(egui::pos2(x, lower), shade(lower));
            if column > 0 {
                let base = 2 * column as u32;
                mesh.add_triangle(base - 2, base - 1, base);
                mesh.add_triangle(base - 1, base, base + 1);
            }
        }
        mesh
    }
}
