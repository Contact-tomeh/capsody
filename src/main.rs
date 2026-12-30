#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg_attr(not(windows), allow(dead_code))]
mod liens;
mod langue;
#[cfg_attr(not(windows), allow(dead_code))]
mod regl;
#[cfg_attr(not(windows), allow(dead_code))]
mod ui;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::lance(std::env::args().any(|a| a == "--demo"));
}

/// Hors Windows : fabrique les images de la documentation, dans le dossier courant.
#[cfg(not(windows))]
fn main() {
    use std::sync::Arc;
    use tiny_skia::{Color, FillRule, LinearGradient, GradientStop, Paint, PathBuilder, Pixmap, Point, Rect, SpreadMode, Transform};
    use ui::*;
    let po = Polices::new();
    // Morceaux et pochettes inventés.
    let morceau = |i: usize| {
        let (t, a, al, c1, c2) = [
            ("Paper Moons", "Nora Vell", "Low Tide", [255u8, 122, 77], [122u8, 31, 61]),
            ("North Pier", "Les Pontons", "Salt Air", [74, 168, 160], [18, 59, 74]),
            ("Noon Sharp", "Oskar Lune", "Yellow Line", [232, 178, 60], [138, 59, 18]),
            ("High Valley", "Mira Sol", "Quiet Maps", [127, 167, 201], [31, 47, 77]),
            ("Side B", "Jo Tandem", "Pink Vinyl", [224, 127, 160], [90, 33, 64]),
        ][i];
        let mut p = Pixmap::new(320, 320).unwrap();
        let col = |c: [u8; 3]| Color::from_rgba8(c[0], c[1], c[2], 255);
        let fond = Paint { shader: LinearGradient::new(Point::from_xy(0., 0.), Point::from_xy(320., 320.), vec![GradientStop::new(0., col(c1)), GradientStop::new(1., col(c2))], SpreadMode::Pad, Transform::identity()).unwrap(), ..Default::default() };
        p.fill_rect(Rect::from_xywh(0., 0., 320., 320.).unwrap(), &fond, Transform::identity(), None);
        let mut blanc = Paint { anti_alias: true, ..Default::default() };
        blanc.set_color_rgba8(255, 250, 240, 225);
        let mut ombre = blanc.clone();
        ombre.set_color_rgba8(0, 0, 0, 90);
        let mut forme = |q: PathBuilder, c: &Paint| p.fill_path(&q.finish().unwrap(), c, FillRule::EvenOdd, Transform::identity(), None);
        let mut q = PathBuilder::new();
        match i {
            0 => {
                q.push_circle(160., 140., 72.);
                forme(q, &blanc);
                let mut q = PathBuilder::new();
                q.push_rect(Rect::from_xywh(0., 200., 320., 120.).unwrap());
                forme(q, &ombre);
            }
            1 => {
                for k in 0..4 {
                    q.push_rect(Rect::from_xywh(0., 90. + k as f32 * 44., 320., 14.).unwrap());
                }
                forme(q, &blanc);
            }
            2 => {
                for k in 0..4 {
                    let x = k as f32 * 90. - 60.;
                    q.move_to(x, 320.);
                    q.line_to(x + 200., 0.);
                    q.line_to(x + 232., 0.);
                    q.line_to(x + 32., 320.);
                    q.close();
                }
                forme(q, &blanc);
            }
            3 => {
                q.push_circle(232., 84., 34.);
                forme(q, &blanc);
                let mut q = PathBuilder::new();
                q.move_to(0., 320.);
                q.line_to(110., 130.);
                q.line_to(180., 240.);
                q.line_to(226., 180.);
                q.line_to(320., 320.);
                q.close();
                forme(q, &ombre);
            }
            _ => {
                for r in [118., 98., 72., 52., 26.] {
                    q.push_circle(160., 160., r);
                }
                forme(q, &blanc);
            }
        }
        Media { titre: t.into(), artiste: a.into(), album: al.into(), pochette: Some(Arc::new(p)), teinte: std::array::from_fn(|k| ((c1[k] as u16 * 2 + c2[k] as u16) / 3) as u8), ..demo() }
    };
    let s = 2.;
    let vue = |nom: &str, c: &Cfg, m: &Media, p: f32, va: f32, t: f32, survol: Option<Hit>| {
        let ve = c.place == "l" || c.place == "r";
        let k = c.place == "k";
        let (cw, ch) = taille_fermee(c, ve, k.then_some(48.));
        let (w, h) = (cw + (largeur_ouverte(c) - cw) * p, ch + (hauteur_ouverte(c) - ch) * p);
        let m = Media { pos: m.pos + t as f64, ..m.clone() };
        let v = Vue { cfg: c, m: &m, s, w: w * s, h: h * s, p, ch: if ve { cw } else { ch } * s, vertical: ve, barre: k, barre_claire: false, vol: 0.62, muet: false, micro_coupe: false, vol_appli: true, va, survol, sur: false, t, tt: t };
        let i = dessine(&v, &po).unwrap();
        let force = if k { p } else { 0.7 + 0.3 * p } * 0.5;
        let (mut o, g) = ombre(w * s, h * s, i.rayon, force, s).unwrap();
        o.draw_pixmap(g as i32, g as i32, i.pm.as_ref(), &Default::default(), Transform::identity(), None);
        o.save_png(format!("{nom}.png")).unwrap();
    };
    let base = |f: &str, p: &str| Cfg { forme: f.into(), place: p.into(), ..Default::default() };
    for (l, en) in [("en", true), ("fr", false)] {
        langue::anglais(en);
        let g = Cfg { grande: true, ..base("gelule", "b") };
        for i in 0..5 {
            vue(&format!("{l}-large{i}"), &g, &morceau(i), 1., 0., 1.3, None);
            vue(&format!("{l}-compacte{i}"), &base("gelule", "b"), &morceau(i), 1., if i == 1 { 1. } else { 0. }, 1.3, None);
        }
        // Démo : la gélule s'ouvre, le volume se déplie, puis elle se referme.
        let c = base("gelule", "b");
        let e = |x: f32| 1. - (1. - x.clamp(0., 1.)).powi(3);
        for n in 0..90 {
            let t = n as f32 / 20.;
            let p = e((t - 0.7) / 0.28) - e((t - 3.8) / 0.28);
            let va = e((t - 2.) / 0.22) - e((t - 3.3) / 0.22);
            vue(&format!("{l}-demo{n:03}"), &c, &morceau(0), p.clamp(0., 1.), va.clamp(0., 1.), t, None);
        }
        for o in 0..8 {
            let c = base("gelule", "k");
            let e = regl::Etat { cfg: &c, media: &morceau(0), onglet: o, survol: None, ecrans: &[(2560, 1440, true), (1920, 1080, false)], ecran: 0, auto: true, bureau: true, demarrer: false, message: "", ton: regl::Ton::Info, clavier: if l == "en" { "Ctrl + Shift + F8" } else { "Ctrl + Maj + F8" }, capte: false, question: Some(1), confirme: false, s: 1.5, windows: [0, 120, 212], version: None };
            regl::dessine_reglages(&e, &po).unwrap().0.save_png(format!("{l}-reglages{o}.png")).unwrap();
        }
    }
    let m = morceau(0);
    vue("f-gelule", &base("gelule", "b"), &m, 0., 0., 1.3, None);
    vue("f-carte", &base("carte", "b"), &morceau(1), 0., 0., 1.3, None);
    vue("f-languette", &base("languette", "t"), &morceau(3), 0., 0., 1.3, None);
    vue("f-noire", &Cfg { fond: "noire".into(), ..base("gelule", "b") }, &morceau(4), 0., 0., 1.3, None);
    vue("f-etroite", &Cfg { largeur: 110., ..base("gelule", "b") }, &morceau(2), 0., 0., 1.3, None);
    vue("f-ronde", &Cfg { largeur: 44., ..base("gelule", "b") }, &morceau(3), 0., 0., 1.3, None);
    vue("f-cote", &base("carte", "r"), &morceau(4), 0., 0., 1.3, None);
    vue("f-barre", &base("gelule", "k"), &m, 0., 0., 1.3, None);
}
