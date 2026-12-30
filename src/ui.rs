//! Tout le dessin de la gélule. Aucun appel à Windows ici, donc testable partout.
use crate::langue::tr;
use ab_glyph::{Font, FontRef, FontVec, GlyphId, PxScale, ScaleFont};
use kurbo::{BezPath, PathEl, RoundedRect, RoundedRectRadii, Shape};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::sync::Arc;
use tiny_skia::*;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Cfg {
    pub ecran: String,
    pub place: String, // tl t tr l r bl b br, ou k pour la barre des tâches
    pub forme: String, // carte, gelule, languette
    pub fond: String,  // verre, noire
    pub arrondi: f32,
    pub taille: f32,
    pub opacite: f32,
    pub animation_ms: f32,
    pub survol: bool,
    pub suit_barre: bool,
    pub cache_plein_ecran: bool,
    pub cache_silence: bool, // disparaît quand rien ne joue
    pub barres: bool,
    pub titre: bool,
    pub progression: bool,
    pub perf: bool,
    pub visible: bool,
    pub ombre: f32, // force de l'ombre, 0 = aucune
    pub mini: bool, // petite barre d'avancement sous le titre
    pub defile: bool,
    pub vol_pc: bool, // la gélule règle tout le PC au lieu de l'appli
    pub liens: bool,
    pub raccourcis: Vec<String>,
    pub accueil_vu: bool,
    pub largeur: f32,
    pub raccourcis_haut: bool,
    pub grande: bool, // version large une fois ouverte
    pub zoom: f32,    // taille de la version ouverte
    pub accent: String,
    pub maj: bool, // prévenir des nouvelles versions
    pub maj_vue: String,
    pub langue: String, // auto, fr, en
    pub clavier: u32, // raccourci pour montrer ou masquer : touches de maintien << 16 | touche, 0 = aucun
}
/// Une combinaison qui ne gêne pas les autres programmes. Maintien : 1 Alt, 2 Ctrl, 4 Maj, 8 Windows.
pub fn touches_valables(maintien: u32, touche: u32) -> bool {
    match touche {
        0x7c..=0x87 => true, // F13 à F24 : personne ne s'en sert, sauf les Stream Deck
        0x73 if maintien == 1 => false, // Alt + F4
        0x70..=0x7b => maintien != 0,
        _ => maintien.count_ones() >= 2,
    }
}
/// Raccourcis disponibles : identifiant, picto, nom, nom court.
pub const RACC: [(&str, &str, &str, &str); 10] = [
    ("micro", "micro", "Couper le micro", "Micro"),
    ("capture", "capture", "Capture d'écran", "Capture"),
    ("bureau", "bureau", "Afficher le bureau", "Bureau"),
    ("verrou", "verrou", "Verrouiller", "Verrouiller"),
    ("rapides", "curseurs", "Réglages rapides", "Réglages"),
    ("notifs", "cloche", "Notifications", "Notifs"),
    ("presse", "presse", "Presse-papiers", "Copies"),
    ("fichiers", "dossier", "Fichiers", "Fichiers"),
    ("vues", "vues", "Toutes les fenêtres", "Fenêtres"),
    ("emoji", "emoji", "Emojis", "Emojis"),
];
impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            ecran: String::new(),
            place: "k".into(),
            forme: "carte".into(),
            fond: "verre".into(),
            arrondi: 12.,
            taille: 100.,
            opacite: 92.,
            animation_ms: 280.,
            survol: true,
            suit_barre: false,
            cache_plein_ecran: true,
            cache_silence: false,
            barres: true,
            titre: true,
            progression: true,
            perf: false,
            visible: true,
            ombre: 45.,
            mini: true,
            defile: true,
            vol_pc: false,
            liens: true,
            raccourcis: ["micro", "capture", "bureau", "verrou"].map(String::from).to_vec(),
            accueil_vu: false,
            largeur: 210.,
            raccourcis_haut: true,
            grande: false,
            zoom: 100.,
            accent: "bleu".into(),
            maj: true,
            maj_vue: String::new(),
            langue: "auto".into(),
            clavier: 0,
        }
    }
}
impl Cfg {
    /// Borne les valeurs : le fichier de réglages et les codes collés ne sont pas fiables.
    pub fn borne(mut self) -> Self {
        let c = |v: f32, a: f32, b: f32, d: f32| if v.is_finite() { v.clamp(a, b) } else { d };
        self.arrondi = c(self.arrondi, 4., 22., 12.);
        self.taille = c(self.taille, 80., 140., 100.);
        self.opacite = c(self.opacite, 25., 100., 92.);
        self.animation_ms = c(self.animation_ms, 0., 700., 280.);
        self.largeur = c(self.largeur, 44., 340., 210.);
        self.zoom = c(self.zoom, 70., 130., 100.);
        self.ombre = c(self.ombre, 0., 100., 45.);
        let mut vus: Vec<String> = vec![];
        for r in self.raccourcis.drain(..) {
            if RACC.iter().any(|x| x.0 == r) && !vus.contains(&r) && vus.len() < 4 {
                vus.push(r);
            }
        }
        self.raccourcis = vus;
        if !["tl", "t", "tr", "l", "r", "bl", "b", "br", "k"].contains(&self.place.as_str()) {
            self.place = "k".into();
        }
        self
    }
    /// Applique un code de style « V1.xxxx » copié depuis la maquette.
    pub fn colle(&self, code: &str) -> Option<Cfg> {
        let brut = b64(code.trim().strip_prefix("V1.")?)?;
        // La maquette encode en Latin-1 : un octet = un caractère.
        let txt: String = brut.iter().map(|&b| b as char).collect();
        let v: serde_json::Value = serde_json::from_str(&txt).ok()?;
        let o = v.as_object()?;
        let (d, mut n) = (Cfg::default(), self.clone());
        let f = |k: &str, d: f32| o.get(k).and_then(|x| x.as_f64()).map(|x| x as f32).unwrap_or(d);
        let b = |k: &str, d: bool| o.get(k).and_then(|x| x.as_bool()).unwrap_or(d);
        let s = |k: &str| o.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        n.arrondi = f("ir", d.arrondi);
        n.taille = f("is", d.taille);
        n.opacite = f("iop", d.opacite);
        n.animation_ms = f("ad", d.animation_ms);
        n.barres = b("eq", true);
        n.titre = b("ti", true);
        n.progression = b("sk", true);
        n.ombre = f("omb", d.ombre);
        n.mini = b("mini", true);
        n.largeur = f("lg", d.largeur);
        n.raccourcis_haut = b("rh", d.raccourcis_haut);
        n.grande = b("gr", false);
        n.zoom = f("zo", d.zoom);
        n.fond = if s("skin") == "Noire" { "noire" } else { "verre" }.into();
        n.forme = match s("shp").as_str() {
            "Gélule" => "gelule",
            "Languette" => "languette",
            _ => "carte",
        }
        .into();
        Some(n.borne())
    }
}
impl Cfg {
    /// Le style de la gélule sous forme de code à partager.
    pub fn code(&self) -> String {
        let forme = match self.forme.as_str() { "gelule" => "Gélule", "languette" => "Languette", _ => "Carte" };
        let a = |v: f32| v.round() as i32;
        let v = serde_json::json!({"shp": forme, "skin": if self.fond == "noire" { "Noire" } else { "Verre" }, "ir": a(self.arrondi), "is": a(self.taille),
            "iop": a(self.opacite), "ad": a(self.animation_ms), "eq": self.barres, "ti": self.titre, "sk": self.progression, "omb": a(self.ombre), "mini": self.mini, "lg": a(self.largeur), "rh": self.raccourcis_haut, "gr": self.grande, "zo": a(self.zoom)});
        const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let o: Vec<u8> = v.to_string().chars().map(|c| c as u8).collect();
        let mut e = String::from("V1.");
        for q in o.chunks(3) {
            let n = (q[0] as u32) << 16 | (*q.get(1).unwrap_or(&0) as u32) << 8 | *q.get(2).unwrap_or(&0) as u32;
            for k in 0..=q.len() {
                e.push(T[(n >> (18 - 6 * k) & 63) as usize] as char);
            }
        }
        e
    }
}
fn b64(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut n) = (vec![], 0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6 | v as u32) & 0xff_ffff;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    Some(out)
}

#[derive(Clone, Default)]
pub struct Media {
    pub present: bool,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub appli: String, // identifiant Windows de l'appli
    pub joue: bool,
    pub pos: f64,
    pub duree: f64,
    pub peut_chercher: bool,
    pub pochette: Option<Arc<Pixmap>>,
    pub teinte: [u8; 3],
    pub aleatoire: Option<bool>, // absent si l'appli ne le permet pas
    pub repete: Option<u8>,      // 0 non, 1 tout, 2 le morceau
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Prec,
    Lecture,
    Suiv,
    Vol,
    VolBarre,
    Position,
    VolCible,
    Reglages,
    Aleatoire,
    Repete,
    Pochette,
    Titre,
    VolZone, // toute la rangée du volume, pour savoir quand la souris en sort
    Racc(u8),
}

pub struct Vue<'a> {
    pub cfg: &'a Cfg,
    pub m: &'a Media,
    pub s: f32, // échelle de l'écran, 1.0 = 96 ppp
    pub w: f32,
    pub h: f32,
    pub p: f32, // 0 fermée, 1 ouverte
    pub ch: f32, // hauteur fermée
    pub vertical: bool,
    pub barre: bool,       // posée sur la barre des tâches visible
    pub barre_claire: bool,
    pub vol: f32,
    pub muet: bool,
    pub micro_coupe: bool,
    pub vol_appli: bool, // le volume affiché est celui de l'appli
    pub va: f32,         // 0 volume replié, 1 déplié
    pub survol: Option<Hit>,
    pub sur: bool,
    pub t: f32,
    pub tt: f32, // temps depuis le début du titre, pour le défilement
}

const OW: f32 = 364.;
const GW: f32 = 600.;
/// Vrai si la rangée du lecteur touche le bas : ses pictos doivent alors suivre l'arrondi des coins.
fn lecteur_en_bas(c: &Cfg) -> bool {
    c.raccourcis_haut || c.raccourcis.is_empty()
}
pub fn largeur_ouverte(c: &Cfg) -> f32 {
    (if c.grande { GW } else { OW }) * c.zoom / 100.
}
pub fn hauteur_ouverte(c: &Cfg) -> f32 {
    let r = |h: f32| if c.raccourcis.is_empty() { 0. } else { h };
    let h = if c.grande { 160. + r(50.) } else { 130. + if c.progression { 34. } else { 0. } + r(52.) - if lecteur_en_bas(c) { 4. } else { 0. } };
    h * c.zoom / 100.
}
/// Taille fermée en unités logiques. `barre` : hauteur dispo si posée dans la barre des tâches.
pub fn taille_fermee(c: &Cfg, vertical: bool, barre: Option<f32>) -> (f32, f32) {
    let z = c.taille / 100.;
    // Sans titre, inutile de garder du vide au milieu.
    let l = |h: f32| if c.titre { c.largeur } else { c.largeur.min(h + if c.barres { 28. } else { 0. }) }.max(h);
    if let Some(b) = barre {
        let h = (b - 8.).clamp(24., 40.);
        return (l(h), h);
    }
    if vertical {
        return (44. * z, if c.barres { 100. * z } else { 44. * z });
    }
    (l(44.) * z, 44. * z)
}

const REG: &[u8] = include_bytes!("../assets/Inter-Medium.otf");
const SEMI: &[u8] = include_bytes!("../assets/Inter-SemiBold.otf");
// Polices de secours, ouvertes seulement si Inter n'a pas le caractère (japonais, arabe, emoji...).
const SECOURS: &[(&str, u32)] = &[
    ("segoeui.ttf", 0), ("seguisym.ttf", 0), ("seguiemj.ttf", 0), ("YuGothM.ttc", 0),
    ("msyh.ttc", 0), ("malgun.ttf", 0), ("Nirmala.ttc", 0), ("LeelawUI.ttf", 0),
];
pub struct Polices {
    reg: FontRef<'static>,
    semi: FontRef<'static>,
    secours: RefCell<Vec<Option<Option<FontVec>>>>,
}
impl Polices {
    pub fn new() -> Self {
        Polices {
            reg: FontRef::try_from_slice(REG).unwrap(),
            semi: FontRef::try_from_slice(SEMI).unwrap(),
            secours: RefCell::new(SECOURS.iter().map(|_| None).collect()),
        }
    }
    /// Renvoie l'indice de la police de secours qui connaît ce caractère.
    fn cherche(&self, c: char) -> Option<usize> {
        let mut v = self.secours.borrow_mut();
        for (i, (nom, idx)) in SECOURS.iter().enumerate() {
            if v[i].is_none() {
                let d = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
                v[i] = Some(std::fs::read(format!("{d}\\Fonts\\{nom}")).ok().and_then(|b| FontVec::try_from_vec_and_index(b, *idx).ok()));
            }
            if let Some(Some(f)) = &v[i] {
                if f.glyph_id(c).0 != 0 {
                    return Some(i);
                }
            }
        }
        None
    }
    fn avance(&self, c: char, taille: f32, gras: bool) -> (Option<usize>, GlyphId, f32) {
        let f = if gras { &self.semi } else { &self.reg };
        let g = f.glyph_id(c);
        if g.0 != 0 {
            return (None, g, f.h_advance_unscaled(g) / f.units_per_em().unwrap_or(1000.) * taille);
        }
        if let Some(i) = self.cherche(c) {
            let v = self.secours.borrow();
            let f = v[i].as_ref().unwrap().as_ref().unwrap();
            let g = f.glyph_id(c);
            return (Some(i), g, f.h_advance_unscaled(g) / f.units_per_em().unwrap_or(1000.) * taille);
        }
        (None, g, taille * 0.6)
    }
    pub fn largeur(&self, t: &str, taille: f32, gras: bool) -> f32 {
        t.chars().filter(|c| visible(*c)).map(|c| self.avance(c, taille, gras).2).sum()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn texte(&self, pm: &mut Pixmap, t: &str, x: f32, base: f32, taille: f32, gras: bool, col: [u8; 4], max: f32) {
        let mut cs: Vec<char> = t.chars().filter(|c| visible(*c)).collect();
        if self.largeur(t, taille, gras) > max {
            let pts = self.avance('…', taille, gras).2;
            let (mut l, mut n) = (0., 0);
            for c in &cs {
                let a = self.avance(*c, taille, gras).2;
                if l + a + pts > max {
                    break;
                }
                l += a;
                n += 1;
            }
            cs.truncate(n);
            while cs.last() == Some(&' ') {
                cs.pop();
            }
            cs.push('…');
        }
        let mut x = x;
        let f0 = if gras { &self.semi } else { &self.reg };
        let mut avant: Option<GlyphId> = None;
        for c in cs {
            let (sec, g, a) = self.avance(c, taille, gras);
            match sec {
                None => {
                    let sc = PxScale::from(taille * f0.height_unscaled() / f0.units_per_em().unwrap_or(1000.));
                    if let Some(p) = avant {
                        x += f0.as_scaled(sc).kern(p, g);
                    }
                    avant = Some(g);
                    glyphe(pm, f0, g, sc, x, base, col);
                }
                Some(i) => {
                    let v = self.secours.borrow();
                    let f = v[i].as_ref().unwrap().as_ref().unwrap();
                    let sc = PxScale::from(taille * f.height_unscaled() / f.units_per_em().unwrap_or(1000.));
                    avant = None;
                    glyphe(pm, f, g, sc, x, base, col);
                }
            }
            x += a;
        }
    }

    /// Une ligne qui défile si elle est trop longue. Renvoie vrai si elle défile.
    #[allow(clippy::too_many_arguments)]
    fn ligne(&self, pm: &mut Pixmap, t: &str, x: f32, base: f32, taille: f32, gras: bool, col: [u8; 4], max: f32, tt: Option<f32>, s: f32) -> bool {
        let l = self.largeur(t, taille, gras);
        let Some(tt) = tt.filter(|_| l > max && max > 20.) else {
            self.texte(pm, t, x, base, taille, gras, col, max);
            return false;
        };
        let (pas, vit) = (l + 36. * s, 32. * s);
        let ph = tt.max(0.) % (2. + pas / vit);
        let off = if ph < 2. { 0. } else { (ph - 2.) * vit };
        let (w, hb) = (max.ceil() as u32, taille * 1.2);
        let Some(mut p) = Pixmap::new(w, (taille * 1.7).ceil() as u32) else { return false };
        self.texte(&mut p, t, -off, hb, taille, gras, col, f32::MAX);
        self.texte(&mut p, t, pas - off, hb, taille, gras, col, f32::MAX);
        // Bords fondus, pour que les lettres n'apparaissent pas d'un coup.
        let f = 14. * s;
        for (i, q) in p.data_mut().chunks_exact_mut(4).enumerate() {
            let px = (i as u32 % w) as f32;
            let mut k = ((w as f32 - px) / f).min(1.);
            if off > 0. {
                k = k.min((px + 1.) / f);
            }
            if k < 1. {
                q.iter_mut().for_each(|v| *v = (*v as f32 * k) as u8);
            }
        }
        pm.draw_pixmap(x.round() as i32, (base - hb).round() as i32, p.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        true
    }
}
fn visible(c: char) -> bool {
    !c.is_control() && !matches!(c as u32, 0xFE00..=0xFE0F | 0x200B..=0x200F | 0x1F3FB..=0x1F3FF)
}
fn glyphe<F: Font>(pm: &mut Pixmap, f: &F, g: GlyphId, sc: PxScale, x: f32, y: f32, col: [u8; 4]) {
    if x < -3. * sc.x || x > pm.width() as f32 {
        return;
    }
    let gl = g.with_scale_and_position(sc, ab_glyph::point(x, y));
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    if let Some(o) = f.outline_glyph(gl) {
        let b = o.px_bounds();
        let d = pm.data_mut();
        o.draw(|gx, gy, c| {
            let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
            if px < 0 || py < 0 || px >= w || py >= h {
                return;
            }
            let a = c.clamp(0., 1.) * col[3] as f32 / 255.;
            let i = ((py * w + px) * 4) as usize;
            for k in 0..3 {
                d[i + k] = (col[k] as f32 * a + d[i + k] as f32 * (1. - a) + 0.5) as u8;
            }
            d[i + 3] = (255. * a + d[i + 3] as f32 * (1. - a) + 0.5) as u8;
        });
    }
}

fn chemin(b: &BezPath) -> Option<Path> {
    let mut p = PathBuilder::new();
    let f = |q: kurbo::Point| (q.x as f32, q.y as f32);
    for e in b.elements() {
        match *e {
            PathEl::MoveTo(a) => p.move_to(f(a).0, f(a).1),
            PathEl::LineTo(a) => p.line_to(f(a).0, f(a).1),
            PathEl::QuadTo(a, b) => p.quad_to(f(a).0, f(a).1, f(b).0, f(b).1),
            PathEl::CurveTo(a, b, c) => p.cubic_to(f(a).0, f(a).1, f(b).0, f(b).1, f(c).0, f(c).1),
            PathEl::ClosePath => p.close(),
        }
    }
    p.finish()
}
pub fn boite(x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> Option<Path> {
    let l = (w.min(h) / 2.).max(0.);
    let r = r.map(|v| v.clamp(0., l) as f64);
    chemin(&RoundedRect::new(x as f64, y as f64, (x + w) as f64, (y + h) as f64, RoundedRectRadii::new(r[0], r[1], r[2], r[3])).to_path(0.05))
}
fn peint(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p
}
pub fn plein(pm: &mut Pixmap, p: Option<Path>, c: [u8; 4]) {
    if let Some(p) = p {
        pm.fill_path(&p, &peint(c), FillRule::Winding, Transform::identity(), None);
    }
}

fn picto(n: &str) -> (&'static str, bool) {
    match n {
        "lecture" => ("M7 4.5v15l13-7.5z", true),
        "pause" => ("M6 4h4v16H6zM14 4h4v16h-4z", true),
        "suiv" => ("M4 5v14l8.5-7zM12.5 5v14L21 12z", true),
        "prec" => ("M20 5v14l-8.5-7zM11.5 5v14L3 12z", true),
        "vol" => ("M3 9.5v5h3.5L11 18.5v-13L6.5 9.5zM14.5 9.5a3.6 3.6 0 0 1 0 5M17.3 6.8a7.4 7.4 0 0 1 0 10.4", false),
        "muet" => ("M3 9.5v5h3.5L11 18.5v-13L6.5 9.5zM15 9.5l5 5M20 9.5l-5 5", false),
        "micro" => ("M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3", false),
        "micro0" => ("M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3M4 4l16 16", false),
        "capture" => ("M4 8h3.5l2-3h5l2 3H20v11H4zM12 10a3.2 3.2 0 1 0 0 6.4 3.2 3.2 0 0 0 0-6.4z", false),
        "bureau" => ("M3 5h18v11H3zM9 20h6M12 16v4", false),
        "roue" => ("M12 8.8a3.2 3.2 0 1 0 0 6.4 3.2 3.2 0 0 0 0-6.4zM10.4 3.5h3.2l.6 2.5 1.9 1.1 2.5-.8 1.6 2.8-1.9 1.8v2.2l1.9 1.8-1.6 2.8-2.5-.8-1.9 1.1-.6 2.5h-3.2l-.6-2.5-1.9-1.1-2.5.8-1.6-2.8 1.9-1.8v-2.2L3.8 9.1l1.6-2.8 2.5.8L9.800 6z", false),
        "curseurs" => ("M4 8h9M17 8h3M4 16h3M11 16h9M15 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM9 14a2 2 0 1 0 0 4 2 2 0 0 0 0-4z", false),
        "cloche" => ("M6 16.5V11a6 6 0 0 1 12 0v5.5l1.500 1.500h-15zM10 20.500h4", false),
        "presse" => ("M8 5H5.500v15.500h13V5H16M8.500 3.500h7v3.500h-7zM9 12h6M9 16h4", false),
        "dossier" => ("M3.500 6h6l2 2.500h9V19h-17z", false),
        "vues" => ("M4 5h7v6H4zM13 5h7v6h-7zM4 13h7v6H4zM13 13h7v6h-7z", false),
        "emoji" => ("M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17zM8.500 14q3.500 3.500 7 0M9 9.500v.500M15 9.500v.500", false),
        "souris" => ("M12 3.500a5.500 5.500 0 0 0-5.500 5.500v6a5.500 5.500 0 0 0 11 0V9A5.500 5.500 0 0 0 12 3.500zM12 7v3.500", false),
        "lien" => ("M9 6H5v13h13v-4M13 4.500h6.500V11M19 5l-8 8", false),
        "place" => ("M3.500 5h17v13h-17zM3.500 15h17M6 16.500h5", false),
        "pinceau" => ("M4 20c0-3 1-5 4-5 2 0 3 1.300 3 2.800C11 20 8 20.500 4 20zM10 14.500L18.500 4.500 20 6l-8.500 9.500", false),
        "aleatoire" => ("M3 7h3.5l9 10H21M3 17h3.5l2.8-3.1M12.7 10.1L15.500 7H21M18.500 4.500L21 7l-2.500 2.500M18.500 14.500L21 17l-2.500 2.500", false),
        "repete" => ("M4 12V9.500A2.500 2.500 0 0 1 6.500 7H20M17.500 4.500L20 7l-2.500 2.500M20 12v2.500a2.500 2.500 0 0 1-2.500 2.500H4M6.500 14.500L4 17l2.500 2.500", false),
        "repete1" => ("M4 12V9.500A2.500 2.500 0 0 1 6.500 7H20M17.500 4.500L20 7l-2.500 2.500M20 12v2.500a2.500 2.500 0 0 1-2.500 2.500H4M6.500 14.500L4 17l2.500 2.500M11 11l1.300-1v4.300", false),
        "aide" => ("M12 3.5a8.5 8.5 0 1 0 0 17 8.5 8.5 0 0 0 0-17zM9.600 9.700a2.500 2.500 0 1 1 3.600 2.200c-.8.400-1.200.9-1.200 1.800M12 16.500v.3", false),
        "haut" => ("M6 15l6-6 6 6", false),
        "bas" => ("M6 9l6 6 6-6", false),
        "coche" => ("M5 12.500l4.500 4.500L19 7.500", false),
        "croix" => ("M6.500 6.500l11 11M17.500 6.500l-11 11", false),
        "info" => ("M12 3.5a8.5 8.5 0 1 0 0 17 8.5 8.5 0 0 0 0-17zM12 11v5.5M12 7.6v.4", false),
        "code" => ("M8.500 7L3.500 12l5 5M15.500 7l5 5-5 5M13.500 4.500l-3 15", false),
        "telecharge" => ("M12 4v11M7.500 10.500L12 15l4.500-4.500M4.500 19.500h15", false),
        "idee" => ("M9 17.500h6M10 20.500h4M12 3.500a6 6 0 0 0-3.500 10.800c.500.500.500 1.200.500 3.200h6c0-2 0-2.700.500-3.200A6 6 0 0 0 12 3.500z", false),
        "bug" => ("M12 7.500a4.500 4.500 0 0 0-4.500 4.500v3a4.500 4.500 0 0 0 9 0v-3A4.500 4.500 0 0 0 12 7.500zM9 8.500L7.500 5M15 8.500L16.500 5M7.500 13.500h-4M20.500 13.500h-4M8 17.500l-3 2M16 17.500l3 2M12 12v7", false),
        "coeur" => ("M12 20C6 15.500 3.500 12.500 3.500 9A4.300 4.300 0 0 1 12 7.500 4.300 4.300 0 0 1 20.500 9c0 3.500-2.500 6.500-8.500 11z", false),
        "verrou" => ("M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3", false),
        _ => ("M9 18V6l10-2v12M9 18a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0zM19 16a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0z", false),
    }
}
pub fn icone(pm: &mut Pixmap, n: &str, cx: f32, cy: f32, t: f32, c: [u8; 4]) {
    let (d, rempli) = picto(n);
    let Some(p) = BezPath::from_svg(d).ok().and_then(|b| chemin(&b)) else { return };
    let k = t / 24.;
    let tr = Transform::from_scale(k, k).post_translate(cx - t / 2., cy - t / 2.);
    if rempli {
        pm.fill_path(&p, &peint(c), FillRule::Winding, tr, None);
    } else {
        let st = Stroke { width: 1.8, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        pm.stroke_path(&p, &peint(c), &st, tr, None);
    }
}
fn pochette(pm: &mut Pixmap, m: &Media, x: f32, y: f32, t: f32, r: f32, fg: [u8; 4]) {
    let Some(b) = boite(x, y, t, t, [r; 4]) else { return };
    if let Some(i) = &m.pochette {
        let k = t / i.width() as f32;
        let pa = Paint {
            anti_alias: true,
            shader: Pattern::new(i.as_ref().as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1., Transform::from_scale(k, k).post_translate(x, y)),
            ..Default::default()
        };
        pm.fill_path(&b, &pa, FillRule::Winding, Transform::identity(), None);
    } else {
        plein(pm, Some(b), [fg[0], fg[1], fg[2], 34]);
        icone(pm, "note", x + t / 2., y + t / 2., t * 0.58, fg);
    }
}
fn egaliseur(pm: &mut Pixmap, x: f32, cy: f32, s: f32, h: f32, joue: bool, t: f32, c: [u8; 4]) {
    for i in 0..4 {
        let f = [5.1, 6.7, 4.3, 7.4][i];
        let k = if joue { 0.3 + 0.7 * (0.5 + 0.5 * (t * f + i as f32 * 1.9).sin()) } else { 0.3 };
        let hh = h * k;
        plein(pm, boite(x + i as f32 * 5. * s, cy - hh / 2., 3. * s, hh, [1.5 * s; 4]), c);
    }
}
pub fn glissiere(pm: &mut Pixmap, x: f32, cy: f32, w: f32, v: f32, s: f32, actif: bool) {
    let v = v.clamp(0., 1.);
    plein(pm, boite(x, cy - 2.5 * s, w, 5. * s, [2.5 * s; 4]), [255, 255, 255, 60]);
    if actif {
        plein(pm, boite(x, cy - 2.5 * s, (w * v).max(5. * s), 5. * s, [2.5 * s; 4]), [255; 4]);
        plein(pm, PathBuilder::from_circle(x + w * v, cy, 7. * s), [255; 4]);
    }
}
fn mm(s: f64) -> String {
    let s = s.max(0.) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
fn mix(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 * k + b[i] as f32 * (1. - k)) as u8)
}

pub struct Image {
    pub pm: Pixmap,
    pub defile: bool,
    pub rayon: f32,
    pub zones: Vec<(Hit, [f32; 4])>,
}

pub fn dessine(v: &Vue, po: &Polices) -> Option<Image> {
    let (s, c) = (v.s, v.cfg);
    let marge = 0f32;
    let (bw, bh) = (v.w.round().max(4.), v.h.round().max(4.));
    let (pw, ph) = ((bw + marge * 2.) as u32, (bh + marge * 2.) as u32);
    let mut pm = Pixmap::new(pw, ph)?;
    let z = if c.place == "k" { 1. } else { c.taille / 100. };
    // Rayons : l'intérieur vaut toujours l'extérieur moins la marge.
    let cap = c.forme == "gelule";
    let r0 = if cap { v.ch / 2. } else { (c.arrondi * s).min(v.ch / 2.) };
    let r1 = if c.grande { if cap { 34. } else { c.arrondi + 12. } } else if cap { 28. } else { c.arrondi + 10. } * s * c.zoom / 100.;
    let r = r0 + (r1 - r0) * v.p;
    let mut rr = [r; 4];
    if c.forme == "languette" && c.place != "k" {
        let q = c.place.as_str();
        let (h, b, l, d) = (q.starts_with('t'), q.starts_with('b'), q.ends_with('l'), q.ends_with('r'));
        rr = [if h || l { 0. } else { r }, if h || d { 0. } else { r }, if b || d { 0. } else { r }, if b || l { 0. } else { r }];
    }
    let corps = boite(marge, marge, bw, bh, rr)?;
    let discret = v.barre && v.p < 0.02;
    let clair = v.barre && v.barre_claire && v.p < 0.5;
    let teinte = if v.m.present { v.m.teinte } else { [70, 70, 76] };
    let fond = if discret {
        let a = if v.sur { 40 } else { 22 };
        if clair { [0, 0, 0, a] } else { [255, 255, 255, a] }
    } else if c.fond == "noire" {
        [22, 22, 24, 255]
    } else {
        let t = mix(teinte, [19, 18, 20], 0.34);
        [t[0], t[1], t[2], (c.opacite * 2.55) as u8]
    };
    pm.fill_path(&corps, &Paint { blend_mode: BlendMode::Source, ..peint(fond) }, FillRule::Winding, Transform::identity(), None);
    if !discret {
        if let Some(b) = boite(marge + 0.5, marge + 0.5, bw - 1., bh - 1., rr) {
            pm.stroke_path(&b, &peint([255, 255, 255, 34]), &Stroke { width: 1., ..Default::default() }, Transform::identity(), None);
        }
    }
    let mut masque = Mask::new(pw, ph)?;
    masque.fill_path(&corps, FillRule::Winding, true, Transform::identity());
    let mut defile = false;
    let tt = (c.defile && !c.perf).then_some(v.tt);
    let acc = mix(teinte, [255, 255, 255], 0.5);
    let pose = |pm: &mut Pixmap, l: &Pixmap, o: f32| {
        pm.draw_pixmap(0, 0, l.as_ref(), &PixmapPaint { opacity: o, ..Default::default() }, Transform::identity(), Some(&masque));
    };

    let o0 = (1. - v.p * 3.).clamp(0., 1.);
    if o0 > 0. {
        let mut l = Pixmap::new(pw, ph)?;
        let fg = if clair { [24, 24, 26, 255] } else { [255; 4] };
        let co = if c.place == "k" { v.ch - 12. * s } else { 30. * z * s };
        let pad = (v.ch - co) / 2.;
        let rc = (r0 - pad).max(3. * s);
        let ce = if clair { let a = mix(teinte, [20, 20, 22], 0.6); [a[0], a[1], a[2], 255] } else { [acc[0], acc[1], acc[2], 255] };
        pochette(&mut l, v.m, marge + pad, marge + pad, co, rc, fg);
        if v.vertical {
            if c.barres {
                egaliseur(&mut l, marge + (bw - 18. * z * s) / 2., marge + v.h - pad - 11. * z * s, z * s, 16. * z * s, v.m.joue, v.t, ce);
            }
        } else {
            // Plus elle est étroite, moins elle en montre : le titre part d'abord, puis les barres.
            let barres = c.barres && bw >= v.ch + 20. * z * s;
            let eq = if barres { 18. * z * s } else { 0. };
            if barres {
                egaliseur(&mut l, marge + bw - pad - 5. * s - eq, marge + v.ch / 2., z * s, 16. * z * s, v.m.joue, v.t, ce);
            }
            let x = pad + co + 10. * z * s;
            if c.titre && bw - x - eq - pad - 14. * s >= 40. * z * s {
                let t = if v.m.present { v.m.titre.as_str() } else { tr("Rien en lecture") };
let lt = bw - x - eq - pad - 14. * s;
                let mini = c.mini && v.m.duree > 0.5;
                let dy = if mini { -3.6 * z * s } else { 0. };
                defile |= po.ligne(&mut l, t, x, v.ch / 2. + 4.7 * z * s + dy, 13. * z * s, false, fg, lt, tt, s);
                if mini {
                    let (y, e, k) = (v.ch / 2. + 8. * z * s, 2.5 * z * s, (v.m.pos / v.m.duree).clamp(0., 1.) as f32);
                    plein(&mut l, boite(x, y, lt, e, [e / 2.; 4]), [fg[0], fg[1], fg[2], 56]);
                    plein(&mut l, boite(x, y, (lt * k).max(e), e, [e / 2.; 4]), ce);
                }
            }
        }
        pose(&mut pm, &l, o0);
    }

    let mut zones = vec![];
    let o1 = ((v.p - 0.35) / 0.65).clamp(0., 1.);
    if o1 > 0. && c.grande {
        let mut l = Pixmap::new(pw, ph)?;
        defile |= grand(&mut l, v, po, bw, r1, acc, tt, &mut zones)?;
        pose(&mut pm, &l, o1);
        if o1 < 0.6 {
            zones.clear();
        }
    } else if o1 > 0. {
        let mut l = Pixmap::new(pw, ph)?;
        let s = s * c.zoom / 100.;
        let blanc = [255; 4];
        let gris = [255, 255, 255, 184];
        let ow = OW * s;
        let rh = c.raccourcis_haut && !c.raccourcis.is_empty();
        let (x0, mut y) = (marge + (bw - ow) / 2. + 14. * s, marge + if rh { 66. } else { 14. } * s);
        let iw = ow - 28. * s;
        let io = (r1 - 14. * s).max(4. * s);
        pochette(&mut l, v.m, x0, y, 52. * s, io, blanc);
        let tx = x0 + 64. * s;
        let tw = iw - 64. * s - if c.barres { 34. * s } else { 0. };
        let mut texte = |l: &mut Pixmap, t: &str, y: f32, ta: f32, gras: bool, col: [u8; 4], hit: Option<Hit>| {
            defile |= po.ligne(l, t, tx, y, ta * s, gras, col, tw, tt, s);
            if let Some(h) = hit.filter(|_| !t.is_empty()) {
                let w = po.largeur(t, ta * s, gras).min(tw);
                if v.survol == Some(h) {
                    plein(l, boite(tx, y + 2.5 * s, w, 1.2 * s, [0.; 4]), col);
                }
                zones.push((h, [tx, y - ta * s, w, ta * s + 4. * s]));
            }
        };
        if !v.m.present {
            texte(&mut l, tr("Rien en lecture"), y + 23. * s, 15., true, blanc, None);
            texte(&mut l, tr("Lance un morceau ou une vidéo"), y + 42. * s, 13., false, gris, None);
        } else {
            let sous = [v.m.artiste.as_str(), v.m.album.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
            texte(&mut l, &v.m.titre, y + 23. * s, 15., true, blanc, Some(Hit::Titre));
            texte(&mut l, &sous, y + 42. * s, 13., false, gris, None);
        }
        if v.m.present {
            zones.push((Hit::Pochette, [x0, y, 52. * s, 52. * s]));
        }
        if c.barres {
            egaliseur(&mut l, x0 + iw - 22. * s, y + 26. * s, s, 16. * s, v.m.joue, v.t, [acc[0], acc[1], acc[2], 255]);
        }
        y += 62. * s;
        if c.progression {
            let ok = v.m.duree > 0.5;
            let (g, d) = if ok { (mm(v.m.pos.min(v.m.duree)), mm(v.m.duree)) } else { ("0:00".into(), "0:00".into()) };
            let (lg, ld) = (po.largeur(&g, 13. * s, false).max(30. * s), po.largeur(&d, 13. * s, false));
            po.texte(&mut l, &g, x0, y + 16.7 * s, 13. * s, false, blanc, 99. * s);
            po.texte(&mut l, &d, x0 + iw - ld, y + 16.7 * s, 13. * s, false, blanc, 99. * s);
            let (a, w) = (x0 + lg + 14. * s, iw - lg - ld - 28. * s);
            glissiere(&mut l, a, y + 12. * s, w, if ok { (v.m.pos / v.m.duree) as f32 } else { 0. }, s, ok);
            if ok && v.m.peut_chercher {
                zones.push((Hit::Position, [a, y - 2. * s, w, 28. * s]));
            }
            y += 34. * s;
        }
        // Les boutons font 40. En bas, les deux des coins sont à 10 du bord, sur le côté comme dessous,
        // et leur arrondi au survol suit celui du coin.
        let bord = if lecteur_en_bas(c) { 4. * s } else { 8. * s };
        let rb = if lecteur_en_bas(c) { (r1 - 10. * s).clamp(4. * s, 20. * s) } else { io };
        let mut bouton = |l: &mut Pixmap, h: Hit, n: &str, x: f32, t: f32, o: f32| {
            if o < 0.03 {
                return;
            }
            if v.survol == Some(h) {
                plein(l, boite(x, y, 40. * s, 40. * s, [rb; 4]), [255, 255, 255, 30]);
            }
            icone(l, n, x + 20. * s, y + 20. * s, t * s, [255, 255, 255, (255. * o) as u8]);
            if o > 0.6 {
                zones.push((h, [x, y, 40. * s, 40. * s]));
            }
        };
        // Volume replié : la lecture est au centre. Déplié : elle glisse à gauche pour laisser la place.
        let va = v.va;
        let g = (x0 + (iw - 128. * s) / 2.) * (1. - va) + (x0 - 6. * s) * va;
        bouton(&mut l, Hit::Prec, "prec", g, 20., 1.);
        bouton(&mut l, Hit::Suiv, "suiv", g + 88. * s, 20., 1.);
        bouton(&mut l, Hit::Reglages, "roue", x0 - bord, 20., (1. - va * 2.5).max(0.));
        let nv = if v.muet || v.vol < 0.005 { "muet" } else { "vol" };
        // L'icône ne bouge pas : le curseur s'ouvre à sa gauche, sous la souris rien ne change.
        bouton(&mut l, Hit::Vol, nv, x0 + iw - 40. * s + bord, 21., 1.);
        rond_lecture(&mut l, g + 64. * s, y + 20. * s, 18.5 * s, v.m.joue, v.survol == Some(Hit::Lecture));
        zones.push((Hit::Lecture, [g + 44. * s, y, 40. * s, 40. * s]));
        if va > 0.5 {
            let mut q = Pixmap::new(pw, ph)?;
            let (a, w) = (x0 + 184. * s, iw - 184. * s - 48. * s);
            glissiere(&mut q, a, y + 20. * s, w, if v.muet { 0. } else { v.vol }, s, true);
            zones.push((Hit::VolBarre, [a - 6. * s, y + 4. * s, w + 12. * s, 32. * s]));
            let (cx, cw) = (x0 + 126. * s, 44. * s);
            plein(&mut q, boite(cx, y + 8. * s, cw, 24. * s, [io.min(12. * s); 4]), [255, 255, 255, if v.survol == Some(Hit::VolCible) { 54 } else { 30 }]);
            let n = if v.vol_appli { tr("Appli") } else { "PC" };
            po.texte(&mut q, n, cx + (cw - po.largeur(n, 12.5 * s, false)) / 2., y + 24.4 * s, 12.5 * s, false, blanc, cw);
            zones.push((Hit::VolCible, [cx, y + 4. * s, cw, 32. * s]));
            l.draw_pixmap(0, 0, q.as_ref(), &PixmapPaint { opacity: va * 2. - 1., ..Default::default() }, Transform::identity(), None);
        }
        if va > 0. {
            zones.push((Hit::VolZone, [x0 + 118. * s, y - 4. * s, iw - 108. * s, 48. * s]));
        }
        y = if rh { marge + 14. * s } else { y + 50. * s };
        let nb = c.raccourcis.len() as f32;
        let lw = (iw - 8. * s * (nb - 1.)) / nb.max(1.);
        for (i, id) in c.raccourcis.iter().enumerate() {
            let Some(k) = RACC.iter().position(|r| r.0 == id) else { continue };
            let h = Hit::Racc(k as u8);
            let x = x0 + i as f32 * (lw + 8. * s);
            let on = id == "micro" && v.micro_coupe;
            plein(&mut l, boite(x, y, lw, 42. * s, [io; 4]), if on { [255; 4] } else { [255, 255, 255, if v.survol == Some(h) { 54 } else { 30 }] });
            icone(&mut l, if on { "micro0" } else { RACC[k].1 }, x + lw / 2., y + 21. * s, 20. * s, if on { [20, 20, 22, 255] } else { blanc });
            zones.push((h, [x, y, lw, 42. * s]));
        }
        pose(&mut pm, &l, o1);
        if o1 < 0.6 {
            zones.clear();
        }
    }
    Some(Image { pm, zones, defile, rayon: r })
}
/// Le bouton lecture : un rond blanc, qui grossit un peu au survol.
fn rond_lecture(l: &mut Pixmap, cx: f32, cy: f32, r: f32, joue: bool, sur: bool) {
    plein(l, PathBuilder::from_circle(cx, cy, if sur { r * 1.06 } else { r }), [255; 4]);
    icone(l, if joue { "pause" } else { "lecture" }, cx, cy, r * 1.05, [24, 22, 26, 255]);
}
/// Le contenu de la version large : grande pochette, tout le lecteur, volume toujours visible.
#[allow(clippy::too_many_arguments)]
fn grand(l: &mut Pixmap, v: &Vue, po: &Polices, bw: f32, r1: f32, acc: [u8; 3], tt: Option<f32>, zones: &mut Vec<(Hit, [f32; 4])>) -> Option<bool> {
    let (s, c, m) = (v.s * v.cfg.zoom / 100., v.cfg, v.m);
    let (blanc, gris) = ([255; 4], [255, 255, 255, 184]);
    let vif = [acc[0], acc[1], acc[2], 255];
    let io = (r1 - 16. * s).max(4. * s);
    let rh = c.raccourcis_haut && !c.raccourcis.is_empty();
    let x0 = (bw - GW * s) / 2. + 16. * s;
    let y0 = if rh { 66. } else { 16. } * s;
    let iw = (GW - 32.) * s;
    pochette(l, m, x0, y0, 128. * s, io, blanc);
    let (x, w) = (x0 + 148. * s, iw - 148. * s);
    let mut defile = false;

    // Le nom de l'appli, en haut à droite : il remplit la place à côté du titre.
    let nom = nom_appli(&m.appli);
    let ln = if m.present { po.largeur(&nom, 12.5 * s, false) + if c.barres { 48. } else { 24. } * s } else { 0. };
    if m.present {
        let px = x + w - ln;
        plein(l, boite(px, y0 + 1. * s, ln, 26. * s, [io.min(13. * s); 4]), [255, 255, 255, 26]);
        if c.barres {
            egaliseur(l, px + 12. * s, y0 + 14. * s, s, 12. * s, m.joue, v.t, vif);
        }
        po.texte(l, &nom, px + ln - 12. * s - po.largeur(&nom, 12.5 * s, false), y0 + 18.4 * s, 12.5 * s, false, blanc, ln);
    }
    let lt = w - ln - if m.present { 16. * s } else { 0. };
    let sous = [m.artiste.as_str(), m.album.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
    let (t1, t2) = if m.present { (m.titre.as_str(), sous.as_str()) } else { (tr("Rien en lecture"), tr("Lance un morceau ou une vidéo")) };
    defile |= po.ligne(l, t1, x, y0 + 21. * s, 20. * s, true, blanc, lt, tt, s);
    defile |= po.ligne(l, t2, x, y0 + 44. * s, 14. * s, false, gris, w, tt, s);
    if m.present {
        let lg = po.largeur(t1, 20. * s, true).min(lt);
        if v.survol == Some(Hit::Titre) {
            plein(l, boite(x, y0 + 25. * s, lg, 1.4 * s, [0.; 4]), blanc);
        }
        zones.push((Hit::Titre, [x, y0, lg, 28. * s]));
        zones.push((Hit::Pochette, [x0, y0, 128. * s, 128. * s]));
    }

    if c.progression {
        let ok = m.duree > 0.5;
        let (g, d) = if ok { (mm(m.pos.min(m.duree)), mm(m.duree)) } else { ("0:00".into(), "0:00".into()) };
        // Même place des deux côtés, pour que la barre soit centrée sur le bouton lecture.
        let lc = po.largeur(&g, 13. * s, false).max(po.largeur(&d, 13. * s, false)).max(30. * s);
        let yy = y0 + 67. * s;
        po.texte(l, &g, x, yy + 4.7 * s, 13. * s, false, blanc, w);
        po.texte(l, &d, x + w - po.largeur(&d, 13. * s, false), yy + 4.7 * s, 13. * s, false, blanc, w);
        let (a, lw) = (x + lc + 12. * s, w - 2. * lc - 24. * s);
        glissiere(l, a, yy, lw, if ok { (m.pos / m.duree) as f32 } else { 0. }, s, ok);
        if ok && m.peut_chercher {
            zones.push((Hit::Position, [a, yy - 12. * s, lw, 24. * s]));
        }
    }

    let mut rond = |l: &mut Pixmap, h: Hit, n: &str, cx: f32, cy: f32, t: f32, col: [u8; 4]| {
        if col[3] < 40 {
            return;
        }
        if v.survol == Some(h) {
            plein(l, boite(cx - 18. * s, cy - 18. * s, 36. * s, 36. * s, [(r1 - 22. * s).clamp(5. * s, 18. * s); 4]), [255, 255, 255, 30]);
        }
        icone(l, n, cx, cy, t * s, col);
        zones.push((h, [cx - 18. * s, cy - 18. * s, 36. * s, 36. * s]));
    };
    // Lecture au centre de la barre. Quand le volume s'ouvre, tout glisse à gauche.
    let va = v.va;
    let cy = y0 + 104. * s;
    let cx = (x + w / 2.) * (1. - va) + (x + 100. * s) * va;
    let eteint = [255, 255, 255, 150];
    if let Some(a) = m.aleatoire {
        rond(l, Hit::Aleatoire, "aleatoire", cx - 86. * s, cy, 18., if a { vif } else { eteint });
    }
    rond(l, Hit::Prec, "prec", cx - 46. * s, cy, 21., blanc);
    rond(l, Hit::Suiv, "suiv", cx + 46. * s, cy, 21., blanc);
    if let Some(r) = m.repete {
        rond(l, Hit::Repete, if r == 2 { "repete1" } else { "repete" }, cx + 86. * s, cy, 18., if r > 0 { vif } else { eteint });
    }
    // La roue répond au volume, de l'autre côté. Elle s'efface quand il s'ouvre.
    rond(l, Hit::Reglages, "roue", x + 24. * s, cy, 20., [255, 255, 255, (255. * (1. - va * 2.5).max(0.)) as u8]);
    // À 40 du bord droit et à 40 du bas : le picto suit l'arrondi du coin.
    let vx = x + w - 24. * s;
    rond(l, Hit::Vol, if v.muet || v.vol < 0.005 { "muet" } else { "vol" }, vx, cy, 21., blanc);
    rond_lecture(l, cx, cy, 20.5 * s, m.joue, v.survol == Some(Hit::Lecture));
    zones.push((Hit::Lecture, [cx - 22. * s, cy - 22. * s, 44. * s, 44. * s]));
    if va > 0.5 {
        let mut q = Pixmap::new(l.width(), l.height())?;
        let px = x + 212. * s;
        plein(&mut q, boite(px, cy - 12. * s, 44. * s, 24. * s, [io.min(12. * s); 4]), [255, 255, 255, if v.survol == Some(Hit::VolCible) { 54 } else { 30 }]);
        let n = if v.vol_appli { tr("Appli") } else { "PC" };
        po.texte(&mut q, n, px + (44. * s - po.largeur(n, 12.5 * s, false)) / 2., cy + 4.4 * s, 12.5 * s, false, blanc, 44. * s);
        zones.push((Hit::VolCible, [px, cy - 16. * s, 44. * s, 32. * s]));
        let (a, lv) = (px + 58. * s, vx - 26. * s - px - 58. * s);
        glissiere(&mut q, a, cy, lv, if v.muet { 0. } else { v.vol }, s, true);
        zones.push((Hit::VolBarre, [a - 6. * s, cy - 16. * s, lv + 12. * s, 32. * s]));
        l.draw_pixmap(0, 0, q.as_ref(), &PixmapPaint { opacity: va * 2. - 1., ..Default::default() }, Transform::identity(), None);
    }
    if va > 0. {
        zones.push((Hit::VolZone, [x + 206. * s, cy - 22. * s, w - 206. * s, 44. * s]));
    }

    let nb = c.raccourcis.len() as f32;
    let lw = (iw - 8. * s * (nb - 1.)) / nb.max(1.);
    let y = if rh { 16. * s } else { 154. * s };
    for (i, id) in c.raccourcis.iter().enumerate() {
        let Some(k) = RACC.iter().position(|r| r.0 == id) else { continue };
        let (h, x) = (Hit::Racc(k as u8), x0 + i as f32 * (lw + 8. * s));
        let on = id == "micro" && v.micro_coupe;
        let col = if on { [20, 20, 22, 255] } else { blanc };
        plein(l, boite(x, y, lw, 40. * s, [io.min(20. * s); 4]), if on { [255; 4] } else { [255, 255, 255, if v.survol == Some(h) { 54 } else { 30 }] });
        let t = tr(RACC[k].3);
        let lt = po.largeur(t, 13. * s, false);
        // Picto et mot forment un bloc, centré dans le bouton.
        let gx = x + (lw - lt - 25. * s) / 2.;
        icone(l, if on { "micro0" } else { RACC[k].1 }, gx + 9. * s, y + 20. * s, 18. * s, col);
        po.texte(l, t, gx + 25. * s, y + 24.7 * s, 13. * s, false, col, lw);
        zones.push((h, [x, y, lw, 40. * s]));
    }
    Some(defile)
}
/// Nom lisible de l'appli à partir de son identifiant Windows.
fn nom_appli(id: &str) -> String {
    let b = id.to_lowercase();
    for (k, n) in [("applemusic", "Apple Music"), ("spotify", "Spotify"), ("msedge", "Microsoft Edge"), ("chrome", "Google Chrome"), ("opera", "Opera"), ("brave", "Brave"), ("vivaldi", "Vivaldi"), ("firefox", "Firefox"), ("308046b0af4a39cb", "Firefox"), ("vlc", "VLC"), ("deezer", "Deezer"), ("tidal", "TIDAL"), ("zunemusic", "Lecteur multimédia")] {
        if b.contains(k) {
            return tr(n).into();
        }
    }
    let n = id.split('!').next().unwrap_or("").split('_').next().unwrap_or("").trim_end_matches(".exe");
    n.rsplit('.').next().filter(|n| !n.is_empty()).unwrap_or(tr("En lecture")).to_string()
}

/// L'ombre vit dans sa propre fenêtre, qui laisse passer les clics. Elle est évidée sous la gélule.
pub fn ombre(w: f32, h: f32, r: f32, force: f32, s: f32) -> Option<(Pixmap, f32)> {
    let m = (24. * s).ceil();
    let (w, h) = (w.round(), h.round());
    let mut pm = Pixmap::new((w + 2. * m) as u32, (h + 2. * m) as u32)?;
    let (pw, dy) = (pm.width() as usize, 5. * s);
    let r = r.min(w.min(h) / 2.);
    let (cx, cy, hx, hy) = (m + w / 2., m + h / 2., w / 2. - r, h / 2. - r);
    let l = m - dy;
    let dist = |x: f32, y: f32| {
        let (qx, qy) = ((x - cx).abs() - hx, (y - cy).abs() - hy);
        qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - r
    };
    for (i, q) in pm.data_mut().chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % pw) as f32 + 0.5, (i / pw) as f32 + 0.5);
        let k = 1. - (dist(x, y - dy) / l).clamp(0., 1.);
        q[3] = (255. * force * k * k * (dist(x, y) + 0.5).clamp(0., 1.)) as u8;
    }
    Some((pm, m))
}

/// Recadre une pochette en carré 160 px et en tire une couleur d'ambiance.
pub fn lit_pochette(octets: &[u8]) -> Option<(Pixmap, [u8; 3])> {
    let mut rd = image::ImageReader::new(std::io::Cursor::new(octets)).with_guessed_format().ok()?;
    let mut lim = image::Limits::default();
    lim.max_alloc = Some(128 << 20);
    rd.limits(lim);
    let i = rd.decode().ok()?;
    let c = i.width().min(i.height());
    let i = i.crop_imm((i.width() - c) / 2, (i.height() - c) / 2, c, c).thumbnail_exact(160, 160).to_rgba8();
    let mut pm = Pixmap::new(160, 160)?;
    let (mut somme, mut poids) = ([0f32; 3], 0f32);
    for (q, d) in i.pixels().zip(pm.pixels_mut()) {
        let [r, g, b, a] = q.0;
        *d = ColorU8::from_rgba(r, g, b, a).premultiply();
        let (mx, mn) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
        let k = (mx - mn) / 255. * (mx / 255.) + 0.01;
        for (s, v) in somme.iter_mut().zip([r, g, b]) {
            *s += v as f32 * k;
        }
        poids += k;
    }
    Some((pm, somme.map(|v| (v / poids) as u8)))
}

/// Fausse lecture, pour essayer la gélule sans musique (option --demo).
pub fn demo() -> Media {
    let mut pm = Pixmap::new(160, 160).unwrap();
    pm.fill(Color::from_rgba8(196, 59, 82, 255));
    plein(&mut pm, PathBuilder::from_circle(80., 76., 40.), [250, 235, 225, 255]);
    plein(&mut pm, boite(0., 100., 160., 60., [0.; 4]), [70, 20, 40, 255]);
    Media { present: true, titre: "Sel sur les vitres".into(), artiste: "Nora Vell".into(), album: "Marée basse".into(), appli: "AppleInc.AppleMusicWin_x!App".into(), aleatoire: Some(true), repete: Some(0), joue: true, pos: 64., duree: 216., peut_chercher: true, pochette: Some(Arc::new(pm)), teinte: [196, 59, 82] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raccourci_clavier_sans_danger() {
        assert!(!touches_valables(2, 0x43)); // Ctrl + C
        assert!(!touches_valables(4, 0x41)); // Maj + A
        assert!(!touches_valables(0, 0x74)); // F5
        assert!(!touches_valables(1, 0x73)); // Alt + F4
        assert!(touches_valables(6, 0x43) && touches_valables(2, 0x77) && touches_valables(0, 0x7c));
    }
    #[test]
    fn code_de_la_maquette() {
        // {"shp":"Gélule","ir":999,"skin":"Noire","eq":false} encodé comme btoa()
        let brut: Vec<u8> = "{\"shp\":\"Gélule\",\"ir\":999,\"skin\":\"Noire\",\"eq\":false}".chars().map(|c| c as u8).collect();
        const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut e = String::from("V1.");
        for q in brut.chunks(3) {
            let n = (q[0] as u32) << 16 | (*q.get(1).unwrap_or(&0) as u32) << 8 | *q.get(2).unwrap_or(&0) as u32;
            for k in 0..=q.len() {
                e.push(T[(n >> (18 - 6 * k) & 63) as usize] as char);
            }
        }
        let c = Cfg { place: "tr".into(), ..Default::default() }.colle(&e).unwrap();
        assert_eq!((c.forme.as_str(), c.fond.as_str(), c.arrondi, c.barres, c.place.as_str()), ("gelule", "noire", 22., false, "tr"));
        let d = Cfg { forme: "languette".into(), ombre: 80., mini: false, largeur: 120., raccourcis_haut: false, grande: true, zoom: 85., ..Default::default() };
        assert_eq!(Cfg::default().colle(&d.code()).unwrap(), d);
        assert!(Cfg::default().colle("V1.zzz").is_none());
        assert!(Cfg::default().colle("n'importe quoi").is_none());
        assert_eq!(Cfg::default().colle("V1.e30").unwrap(), Cfg::default());
    }
    #[test]
    fn dessine_partout_sans_planter() {
        let po = Polices::new();
        for forme in ["carte", "gelule", "languette"] {
            for place in ["tl", "t", "tr", "l", "r", "bl", "b", "br", "k"] {
                for s in [1., 1.25, 2.] {
                    for p in [0., 0.01, 0.3, 0.7, 1.] {
                        let c = Cfg { forme: forme.into(), place: place.into(), ..Default::default() };
                        let ve = place == "l" || place == "r";
                        let m = Media { titre: "Un titre vraiment très très long 日本語 👋🏻".into(), ..demo() };
                        for l in [44., 60., 90., 210., 340.] {
                        let c = Cfg { largeur: l, raccourcis_haut: l > 100., grande: l < 100., zoom: 60. + l / 3., ..c.clone() };
                        let (cw, ch) = taille_fermee(&c, ve, (place == "k").then_some(48.));
                        let (w, h) = (cw + (largeur_ouverte(&c) - cw) * p, ch + (hauteur_ouverte(&c) - ch) * p);
                        let v = Vue { cfg: &c, m: &m, s, w: w * s, h: h * s, p, ch: ch.min(cw) * s, vertical: ve, barre: place == "k", barre_claire: false, vol: 0.6, muet: false, micro_coupe: true, vol_appli: true, va: 1., survol: None, sur: false, t: 1., tt: 5. };
                        assert!(dessine(&v, &po).is_some());
                        }
                    }
                }
            }
        }
    }
}
