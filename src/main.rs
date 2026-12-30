#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg_attr(not(windows), allow(dead_code))]
mod liens;
mod regl;
mod ui;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::lance(std::env::args().any(|a| a == "--demo"));
}

/// Hors Windows : fabrique des aperçus PNG du dessin.
#[cfg(not(windows))]
fn main() {
    use ui::*;
    let po = Polices::new();
    let m = demo();
    let rien = Media::default();
    let long = Media { titre: "Un titre vraiment beaucoup trop long pour tenir sur une ligne".into(), artiste: "Kaïs Orme, Nora Vell, Les Pontons et plein d'autres invités".into(), teinte: [60, 120, 190], ..demo() };
    let mut n = 0;
    let mut un = |c: Cfg, m: &Media, p: f32, claire: bool, vo: bool| {
        let ve = c.place == "l" || c.place == "r";
        let k = c.place == "k";
        let s = 2.;
        let (cw, ch) = taille_fermee(&c, ve, k.then_some(48.));
        let (w, h) = (cw + (largeur_ouverte(&c) - cw) * p, ch + (hauteur_ouverte(&c) - ch) * p);
        let v = Vue { cfg: &c, m, s, w: w * s, h: h * s, p, ch: ch.min(if ve { cw } else { ch }) * s, vertical: ve, barre: k, barre_claire: claire, vol: 0.62, muet: false, micro_coupe: vo, vol_appli: true, va: if vo { 1. } else { 0. }, survol: Some(Hit::Titre), sur: false, t: 1.3, tt: 4. };
        dessine(&v, &po).unwrap().pm.save_png(format!("apercu{n}.png")).unwrap();
        n += 1;
    };
    let c = |f: &str, p: &str| Cfg { forme: f.into(), place: p.into(), ..Default::default() };
    let long = Media { titre: "Un titre vraiment beaucoup trop long pour tenir".into(), artiste: "Kaïs Orme, Nora Vell, Les Pontons et bien d'autres".into(), ..demo() };
    for l in [44., 70., 120., 210., 320.] {
        un(Cfg { largeur: l, ..c("gelule", "b") }, &m, 0., false, false);
    }
    un(c("gelule", "t"), &m, 1., false, true);
    un(Cfg { raccourcis_haut: false, ..c("gelule", "t") }, &m, 1., false, false);
    un(Cfg { grande: true, ..c("gelule", "b") }, &m, 1., false, false);
    un(Cfg { grande: true, ..c("gelule", "b") }, &m, 1., false, true);
    un(Cfg { grande: true, raccourcis_haut: false, ..c("carte", "b") }, &long, 1., false, true);
    for o in 0..8 {
        let c = Cfg { forme: "gelule".into(), ..Default::default() };
        let e = regl::Etat { cfg: &c, media: &m, onglet: o, survol: None, ecrans: &[(1920, 1080, true), (2560, 1440, false), (1920, 1080, false)], ecran: 0, auto: false, bureau: true, demarrer: false, message: if o == 5 { "Code copié" } else if o == 3 { "Quatre maximum, enlèves-en un." } else { "" }, ton: if o == 3 { regl::Ton::Rate } else { regl::Ton::Bien }, question: Some(1), confirme: o == 6, s: 1.25, windows: [0, 120, 212], version: (o == 6).then_some("0.4.0") };
        regl::dessine_reglages(&e, &po).unwrap().0.save_png(format!("regl{o}.png")).unwrap();
    }
    for t in [16u32, 20, 24, 32, 40, 48, 64, 256] {
        let mut p = tiny_skia::Pixmap::new(t, t).unwrap();
        regl::logo(&mut p, 0., 0., t as f32);
        p.save_png(format!("logo{t}.png")).unwrap();
    }
}
