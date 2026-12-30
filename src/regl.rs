//! Fenêtre de paramètres : dessin et zones cliquables. Aucun appel à Windows ici.
use crate::langue::tr;
use crate::ui::*;
use tiny_skia::*;

pub const LR: f32 = 780.;
pub const HR: f32 = 620.;
pub const ONGLETS: [(&str, &str); 8] = [("Découvrir", "souris"), ("Apparence", "pinceau"), ("Place", "place"), ("Contenu", "curseurs"), ("Son et liens", "vol"), ("Général", "roue"), ("Infos", "info"), ("Aide", "aide")];
/// Les questions qui reviennent. Le même texte est dans le README.
pub const AIDE: [(&str, &str); 8] = [
    ("Je ne vois plus Capsody, où est-il ?", "Relance le programme, ou clique sur son icône près de l'heure. Elle est parfois rangée derrière la petite flèche. S'il disparaît avec la barre des tâches, ça se règle dans Place."),
    ("Où ranger le fichier capsody.exe ?", "Dans un dossier qui ne bougera pas, par exemple Documents, puis Capsody. Si tu le déplaces, relance-le une fois : le démarrage et les raccourcis suivront."),
    ("Ma musique joue, mais rien ne s'affiche", "Capsody montre ce que l'appli annonce à Windows. Relance l'appli, puis essaie avec une vidéo. Si la vidéo s'affiche, c'est l'appli qui n'annonce rien."),
    ("Je n'arrive pas à avancer dans Apple Music", "Sa fenêtre doit être ouverte, même réduite. Capsody déplace son curseur à ta place, et une mise à jour d'Apple Music peut casser cette astuce. Si ça arrive, signale-le dans Infos."),
    ("Le volume d'Apple Music ne bouge pas à l'écran", "C'est normal. Capsody règle le volume de l'appli dans Windows, et les deux se cumulent. Avec 100 % d'un côté et 50 % de l'autre, tu entends 50 %."),
    ("Ça prend de la place en jeu ou en film", "Active « Se cache en plein écran » dans Place. Pour alléger encore, le mode perf dans Général coupe les animations."),
    ("Est-ce que Capsody envoie mes données ?", "Non. Il contacte Apple quand tu cliques sur un morceau Apple Music, pour trouver sa page, et GitHub pour les mises à jour. Les deux se coupent, dans Son et liens et dans Infos."),
    ("Comment garder mon style, ou désinstaller ?", "Tes réglages restent sur ce PC même sans le fichier. Pour les garder ailleurs, colle ton code de style dans une note. Pour désinstaller, coupe le démarrage et les raccourcis dans Général, quitte, puis supprime le fichier."),
];
/// Couleurs d'accent, les mêmes que Camerist, plus celle de Windows.
pub const ACCENTS: [(&str, [u8; 3]); 6] = [("bleu", [61, 122, 245]), ("violet", [122, 92, 240]), ("vert", [18, 154, 107]), ("ambre", [230, 160, 32]), ("rose", [220, 61, 122]), ("tomate", [229, 72, 59])];
pub const LANGUES: [(&str, &str); 3] = [("auto", "Comme Windows"), ("fr", "Français"), ("en", "English")];
pub const LIENS: [(&str, &str); 5] = [("Code sur GitHub", "code"), ("Toutes les versions", "telecharge"), ("Proposer une idée", "idee"), ("Signaler un problème", "bug"), ("Soutenir le projet", "coeur")];
pub const PLACES: [(&str, &str); 9] = [
    ("tl", "en haut à gauche"), ("t", "en haut au centre"), ("tr", "en haut à droite"), ("l", "sur le côté gauche"), ("r", "sur le côté droit"),
    ("bl", "en bas à gauche"), ("b", "en bas au centre"), ("br", "en bas à droite"), ("k", "dans la barre des tâches"),
];
pub const FORMES: [(&str, &str); 3] = [("carte", "Carte"), ("gelule", "Gélule"), ("languette", "Languette")];
pub const FONDS: [(&str, &str); 2] = [("verre", "Couleur de la pochette"), ("noire", "Noire")];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Onglet(u8),
    Forme(u8),
    Fond(u8),
    Curseur(u8),
    Bascule(u8),
    Place(u8, u8),
    Racc(u8),
    VolPc(bool),
    Montrer,
    Copier,
    Coller,
    Reinit,
    Quitter,
    RaccHaut(bool),
    Grande(bool),
    Accent(u8),
    Langue(u8),
    Verifier,
    Telecharger,
    Lien(u8),
    Question(u8),
    ReinitOui,
    ReinitNon,
    Touche,
    SansTouche,
}
/// Couleur du petit message : simple info, réussite, échec.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Ton {
    #[default]
    Info,
    Bien,
    Rate,
}
/// Curseurs : nom, minimum, maximum, unité.
pub const CURSEURS: [(&str, f32, f32, &str); 7] = [("Arrondi", 4., 22., " px"), ("Taille", 80., 140., " %"), ("Opacité", 25., 100., " %"), ("Ombre", 0., 100., " %"), ("Durée de l'animation", 0., 700., " ms"), ("Largeur", 44., 340., " px"), ("Taille, ouverte", 70., 130., " %")];
pub fn curseur(c: &mut Cfg, i: u8) -> &mut f32 {
    match i {
        0 => &mut c.arrondi,
        1 => &mut c.taille,
        2 => &mut c.opacite,
        3 => &mut c.ombre,
        5 => &mut c.largeur,
        6 => &mut c.zoom,
        _ => &mut c.animation_ms,
    }
}
/// Interrupteurs : nom, explication.
pub const BASCULES: [(&str, &str); 15] = [
    ("S'ouvre au survol", "Sinon, il faut cliquer dessus."),
    ("Se cache avec la barre des tâches", "Utile si ta barre se masque toute seule."),
    ("Se cache en plein écran", "Pour les jeux et les films."),
    ("Titre du morceau", ""),
    ("Avancement sous le titre", ""),
    ("Barres animées", ""),
    ("Barre de lecture, une fois ouverte", ""),
    ("Textes longs qui défilent", ""),
    ("Trouver la page du morceau au clic", ""),
    ("Mode perf", "Coupe toutes les animations."),
    ("Lancer avec Windows", ""),
    ("Prévenir des nouvelles versions", "Demande à GitHub toutes les 6 heures."),
    ("Raccourci sur le bureau", ""),
    ("Dans le menu Démarrer", ""),
    ("Se cache quand rien ne joue", "Après 10 secondes de silence. Elle revient dès que ça joue."),
];
pub fn bascule(c: &mut Cfg, i: u8) -> Option<&mut bool> {
    Some(match i {
        0 => &mut c.survol,
        1 => &mut c.suit_barre,
        2 => &mut c.cache_plein_ecran,
        3 => &mut c.titre,
        4 => &mut c.mini,
        5 => &mut c.barres,
        6 => &mut c.progression,
        7 => &mut c.defile,
        8 => &mut c.liens,
        9 => &mut c.perf,
        11 => &mut c.maj,
        14 => &mut c.cache_silence,
        _ => return None, // démarrage et raccourcis : c'est Windows qui sait
    })
}

pub struct Etat<'a> {
    pub cfg: &'a Cfg,
    pub media: &'a Media,
    pub onglet: u8,
    pub survol: Option<Act>,
    pub ecrans: &'a [(i32, i32, bool)],
    pub ecran: usize,
    pub auto: bool,
    pub bureau: bool,
    pub demarrer: bool,
    pub message: &'a str,
    pub ton: Ton,
    pub clavier: &'a str, // le raccourci en toutes lettres, vide s'il n'y en a pas
    pub capte: bool,      // on attend que tu appuies sur les touches
    pub question: Option<u8>,
    pub confirme: bool, // la remise à zéro attend une réponse
    pub s: f32,
    pub windows: [u8; 3],        // couleur d'accent de Windows
    pub version: Option<&'a str>, // nouvelle version disponible
}
type Zones = Vec<(Act, [f32; 4])>;
const FOND: [u8; 4] = [28, 27, 31, 255];
const PANNEAU: [u8; 4] = [38, 37, 42, 255];
const CASE: [u8; 4] = [56, 54, 61, 255];
const CASE2: [u8; 4] = [72, 70, 78, 255];
const TXT: [u8; 4] = [255; 4];
const GRIS: [u8; 4] = [186, 183, 192, 255];

struct D<'a> {
    pm: Pixmap,
    z: Zones,
    po: &'a Polices,
    e: &'a Etat<'a>,
    acc: [u8; 4],
    encre: [u8; 4],
    textes: Vec<(String, [f32; 4])>, // sert au test qui interdit les chevauchements
}
fn clair(c: [u8; 4]) -> [u8; 4] {
    [c[0], c[1], c[2]].map(|v| v + (255 - v) / 6).into_iter().chain([255]).collect::<Vec<_>>().try_into().unwrap()
}
/// Une couleur d'accent assez claire pour se voir sur le fond sombre, et l'encre qui se lit dessus.
fn accent(nom: &str, windows: [u8; 3]) -> ([u8; 4], [u8; 4]) {
    let lum = |c: [u8; 3]| (0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32) / 255.;
    let mut c = ACCENTS.iter().find(|a| a.0 == nom).map(|a| a.1).unwrap_or(windows);
    while lum(c) < 0.36 {
        c = c.map(|v| v + (255 - v) / 8 + 1);
    }
    ([c[0], c[1], c[2], 255], if lum(c) > 0.6 { [20, 20, 24, 255] } else { [255; 4] })
}
impl D<'_> {
    fn t(&mut self, t: &str, x: f32, y: f32, ta: f32, gras: bool, c: [u8; 4]) {
        let (s, t) = (self.e.s, tr(t));
        self.ecrit(t, x, y, ta, gras, c, s);
    }
    /// Un texte déjà traduit.
    #[allow(clippy::too_many_arguments)]
    fn ecrit(&mut self, t: &str, x: f32, y: f32, ta: f32, gras: bool, c: [u8; 4], s: f32) {
        self.textes.push((t.into(), [x, y - ta * 0.74, self.po.largeur(t, ta, gras), ta * 0.95]));
        self.po.texte(&mut self.pm, t, x * s, y * s, ta * s, gras, c, (LR - x - 12.) * s);
    }
    fn l(&self, t: &str, ta: f32, gras: bool) -> f32 {
        self.po.largeur(tr(t), ta, gras)
    }
    fn b(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: [u8; 4]) {
        let s = self.e.s;
        plein(&mut self.pm, boite(x * s, y * s, w * s, h * s, [r * s; 4]), c);
    }
    fn i(&mut self, n: &str, x: f32, y: f32, t: f32, c: [u8; 4]) {
        let s = self.e.s;
        icone(&mut self.pm, n, x * s, y * s, t * s, c);
    }
    fn zone(&mut self, a: Act, x: f32, y: f32, w: f32, h: f32) {
        let s = self.e.s;
        self.z.push((a, [x * s, y * s, w * s, h * s]));
    }
    fn sur(&self, a: Act) -> bool {
        self.e.survol == Some(a)
    }
    /// Un paragraphe, coupé entre les mots. Renvoie le bas du texte.
    fn para(&mut self, t: &str, x: f32, mut y: f32, w: f32, c: [u8; 4]) -> f32 {
        let mut ligne = String::new();
        for m in tr(t).split(' ') {
            let essai = if ligne.is_empty() { m.to_string() } else { format!("{ligne} {m}") };
            if self.po.largeur(&essai, 13.5, false) > w && !ligne.is_empty() {
                self.ecrit(&ligne, x, y, 13.5, false, c, self.e.s);
                y += 20.;
                ligne = m.to_string();
            } else {
                ligne = essai;
            }
        }
        self.ecrit(&ligne, x, y, 13.5, false, c, self.e.s);
        y
    }
    fn bouton(&mut self, a: Act, t: &str, x: f32, y: f32, fort: bool) -> f32 {
        let w = self.l(t, 14., true) + 34.;
        let c = if fort { if self.sur(a) { clair(self.acc) } else { self.acc } } else if self.sur(a) { CASE2 } else { CASE };
        self.b(x, y, w, 40., 12., c);
        self.t(t, x + 17., y + 25., 14., true, if fort { self.encre } else { TXT });
        self.zone(a, x, y, w, 40.);
        w
    }
    fn choix(&mut self, nom: &str, y: f32, l: &[(&str, Act, bool)]) {
        if !nom.is_empty() {
            self.t(nom, X, y + 23., 14.5, false, TXT);
        }
        let ws: Vec<f32> = l.iter().map(|o| self.l(o.0, 13.5, false) + 26.).collect();
        let tot: f32 = ws.iter().sum::<f32>() + 6.;
        let mut x = X + W - tot;
        self.b(x, y, tot, 36., 12., [18, 17, 20, 255]);
        x += 3.;
        for (o, w) in l.iter().zip(ws) {
            if o.2 {
                self.b(x, y + 3., w, 30., 9., CASE2);
            } else if self.sur(o.1) {
                self.b(x, y + 3., w, 30., 9., PANNEAU);
            }
            self.t(o.0, x + 13., y + 22.6, 13.5, false, if o.2 { TXT } else { GRIS });
            self.zone(o.1, x, y, w, 36.);
            x += w;
        }
    }
    fn curseur(&mut self, i: u8, y: f32, note: Option<&str>) {
        let (nom, a, b, u) = CURSEURS[i as usize];
        let mut c = self.e.cfg.clone();
        let v = *curseur(&mut c, i);
        self.t(nom, X, y + 23., 14.5, false, if note.is_some() { GRIS } else { TXT });
        if let Some(n) = note {
            self.t(n, X + 190., y + 23., 13., false, GRIS);
            return;
        }
        let (s, x, w) = (self.e.s, X + 190., W - 190. - 70.);
        let k = ((v - a) / (b - a)).clamp(0., 1.);
        self.b(x, y + 15., w, 6., 3., CASE2);
        self.b(x, y + 15., (w * k).max(6.), 6., 3., self.acc);
        let r = if self.sur(Act::Curseur(i)) { 10. } else { 9. };
        plein(&mut self.pm, PathBuilder::from_circle((x + w * k) * s, (y + 18.) * s, r * s), TXT);
        let t = format!("{}{u}", v.round());
        let l = self.po.largeur(&t, 13.5, false);
        self.ecrit(&t, X + W - l, y + 23., 13.5, false, GRIS, s);
        self.zone(Act::Curseur(i), x, y, w, 36.);
    }
    fn bascule(&mut self, i: u8, y: f32) -> f32 {
        let (nom, note) = BASCULES[i as usize];
        let mut c = self.e.cfg.clone();
        let on = bascule(&mut c, i).map(|b| *b).unwrap_or(match i { 12 => self.e.bureau, 13 => self.e.demarrer, _ => self.e.auto });
        let a = Act::Bascule(i);
        let h = if note.is_empty() { 40. } else { 52. };
        self.t(nom, X, y + 24., 14.5, false, TXT);
        if !note.is_empty() {
            self.t(note, X, y + 42., 13., false, GRIS);
        }
        let x = X + W - 46.;
        self.b(x, y + 6., 46., 27., 13.5, if on { self.acc } else if self.sur(a) { CASE2 } else { CASE });
        let s = self.e.s;
        plein(&mut self.pm, PathBuilder::from_circle((x + if on { 32.5 } else { 13.5 }) * s, (y + 19.5) * s, 10. * s), TXT);
        self.zone(a, X, y, W, h);
        h
    }
    fn apercu(&mut self, y: f32) {
        self.b(X, y, W, 92., 16., [109, 130, 150, 255]);
        self.b(X, y + 46., W, 46., 16., [84, 101, 120, 255]);
        self.b(X, y + 46., W, 20., 0., [84, 101, 120, 255]);
        let s = self.e.s;
        let demo;
        let m = if self.e.media.present { self.e.media } else { demo = crate::ui::demo(); &demo };
        let c = Cfg { place: if self.e.cfg.forme == "languette" { "t" } else { "b" }.into(), ..self.e.cfg.clone() };
        let (w, h) = taille_fermee(&c, false, None);
        let v = Vue { cfg: &c, m, s, w: w * s, h: h * s, p: 0., ch: h * s, vertical: false, barre: false, barre_claire: false, vol: 0.5, muet: false, micro_coupe: false, vol_appli: true, va: 0., survol: None, sur: false, t: 1.3, tt: 0. };
        let Some(i) = crate::ui::dessine(&v, self.po) else { return };
        let (x, y) = ((X + (W - w) / 2.) * s, if c.forme == "languette" { y * s } else { (y + (92. - h) / 2.) * s });
        if c.ombre > 0. {
            if let Some((o, g)) = ombre(w * s, h * s, i.rayon, c.ombre / 100., s) {
                self.pm.draw_pixmap((x - g) as i32, (y - g) as i32, o.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
        }
        self.pm.draw_pixmap(x as i32, y as i32, i.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
}
const X: f32 = 236.;
const W: f32 = LR - X - 32.;

pub fn dessine_reglages(e: &Etat, po: &Polices) -> Option<(Pixmap, Zones)> {
    dessine(e, po).map(|d| (d.pm, d.z))
}
fn dessine<'a>(e: &'a Etat<'a>, po: &'a Polices) -> Option<D<'a>> {
    let s = e.s;
    let (acc, encre) = accent(&e.cfg.accent, e.windows);
    let mut d = D { textes: vec![], acc, encre, pm: Pixmap::new((LR * s).round() as u32, (HR * s).round() as u32)?, z: vec![], po, e };
    d.pm.fill(Color::from_rgba8(FOND[0], FOND[1], FOND[2], 255));
    d.b(12., 12., 196., HR - 24., 18., PANNEAU);
    d.t("Capsody", 32., 48., 19., true, TXT);
    for (i, (n, p)) in ONGLETS.iter().enumerate() {
        let (y, a, on) = (68. + i as f32 * 44., Act::Onglet(i as u8), e.onglet == i as u8);
        if on || d.sur(a) {
            d.b(20., y, 180., 40., 11., if on { CASE2 } else { CASE });
        }
        d.i(p, 42., y + 20., 20., if on { clair(d.acc) } else { GRIS });
        d.t(n, 62., y + 25., 14.5, on, if on { TXT } else { GRIS });
        d.zone(a, 20., y, 180., 42.);
    }
    let titre = ["Capsody est prêt", "Apparence", "Place", "Contenu", "Son et liens", "Général", "Infos", "Aide"][e.onglet.min(7) as usize];
    d.t(titre, X, 56., 26., true, TXT);
    let c = e.cfg;
    match e.onglet {
        0 => {
            let ou = PLACES.iter().find(|p| p.0 == c.place).map(|p| p.1).unwrap_or("");
            let t = tr("Ta gélule est {}, sur l'écran {}.").replacen("{}", tr(ou), 1).replacen("{}", &(e.ecran + 1).to_string(), 1);
            d.ecrit(&t, X, 86., 15., false, GRIS, s);
            let l = [
                ("souris", if c.survol { "Passe la souris dessus" } else { "Clique dessus" }, "Elle s'ouvre avec le lecteur, le volume et tes raccourcis."),
                ("vol", "Tourne la molette", "Ça règle le volume. Un clic sur le haut-parleur coupe le son."),
                ("lien", "Clique sur la pochette ou le titre", "Ça ouvre le morceau dans Apple Music, ou l'onglet de ta vidéo."),
                ("roue", "Clique sur la roue crantée", "Tu reviens ici pour tout personnaliser."),
                ("place", "Tu ne la vois plus ?", "Relance le programme, ou clique sur son icône près de l'heure."),
            ];
            for (i, (p, t, n)) in l.iter().enumerate() {
                let y = 112. + i as f32 * 78.;
                d.b(X, y, W, 68., 16., PANNEAU);
                d.b(X + 12., y + 12., 44., 44., 12., CASE);
                d.i(p, X + 34., y + 34., 23., d.acc);
                d.t(t, X + 72., y + 30., 15., true, TXT);
                d.t(n, X + 72., y + 50., 13.5, false, GRIS);
            }
            let w = d.bouton(Act::Montrer, "Me la montrer", X, 526., true);
            d.bouton(Act::Onglet(2), "Choisir sa place", X + w + 10., 526., false);
        }
        1 => {
            d.apercu(78.);
            let f: Vec<_> = FORMES.iter().enumerate().map(|(i, f)| (f.1, Act::Forme(i as u8), c.forme == f.0)).collect();
            d.choix("Forme", 180., &f);
            let f: Vec<_> = FONDS.iter().enumerate().map(|(i, f)| (f.1, Act::Fond(i as u8), c.fond == f.0)).collect();
            d.choix("Fond", 220., &f);
            d.choix("Une fois ouverte", 260., &[("Compacte", Act::Grande(false), !c.grande), ("Large", Act::Grande(true), c.grande)]);
            d.curseur(6, 300., None);
            d.curseur(5, 338., None);
            d.curseur(1, 376., None);
            d.curseur(0, 414., (c.forme == "gelule").then_some("La forme gélule est toujours ronde."));
            d.curseur(2, 452., (c.fond == "noire").then_some("Le fond noir est toujours plein."));
            d.curseur(3, 490., None);
            d.curseur(4, 528., None);
            d.t("Étroite, elle n'affiche plus que la pochette et les barres, puis la pochette seule.", X, 582., 13., false, GRIS);
        }
        2 => {
            d.t("Clique à l'endroit où tu la veux. La bande du bas, c'est la barre des tâches.", X, 86., 14., false, GRIS);
            let n = e.ecrans.len().clamp(1, 4);
            let w = ((W - 14. * (n as f32 - 1.)) / n as f32).min(249.);
            for (i, (lx, ly, pr)) in e.ecrans.iter().take(4).enumerate() {
                let (x, y) = (X + i as f32 * (w + 14.), 108.);
                d.b(x, y, w, 176., 16., PANNEAU);
                let cw = (w - 16.) / 3.;
                for (k, p) in PLACES.iter().enumerate() {
                    let (px, py, pw, ph) = match p.0 {
                        "k" => (x + 8., y + 134., w - 16., 34.),
                        q => {
                            let gx = if q.ends_with('l') { 0. } else if q.ends_with('r') { 2. } else { 1. };
                            let gy = if q.starts_with('t') { 0. } else if q.starts_with('b') { 2. } else { 1. };
                            (x + 8. + gx * cw, y + 8. + gy * 41., cw, 39.)
                        }
                    };
                    let a = Act::Place(i as u8, k as u8);
                    let on = e.ecran == i && c.place == p.0;
                    d.b(px + 1.5, py + 1.5, pw - 3., ph - 3., 9., if on { CASE2 } else if d.sur(a) { CASE } else if p.0 == "k" { [28, 27, 31, 255] } else { PANNEAU });
                    let (mw, mh) = if p.0 == "l" || p.0 == "r" { (7., 20.) } else { (24., 8.) };
                    d.b(px + (pw - mw) / 2., py + (ph - mh) / 2., mw, mh, 4., if on { d.acc } else { [120, 117, 128, 255] });
                    d.zone(a, px, py, pw, ph);
                }
                let nom = format!("{}", i + 1);
                let l = po.largeur(&nom, 20., true);
                d.ecrit(&nom, x + (w - l) / 2., y + 76., 20., true, GRIS, s);
                if n < 3 {
                    let t = format!("{lx} × {ly}");
                    d.ecrit(&if *pr { tr("{}, principal").replace("{}", &t) } else { t }, x + 4., y + 196., 13., false, GRIS, s);
                } else {
                    d.ecrit(&format!("{lx} × {ly}"), x + 4., y + 194., 13., false, GRIS, s);
                    if *pr {
                        d.t("principal", x + 4., y + 211., 13., false, GRIS);
                    }
                }
            }
            let mut y = 336.;
            for i in [0, 14, 2, 1] {
                y += d.bascule(i, y) + 8.;
            }
        }
        3 => {
            d.apercu(78.);
            let mut y = 182.;
            for i in [3, 4, 5, 6, 7] {
                y += d.bascule(i, y);
            }
            d.choix("", 386., &[("En bas", Act::RaccHaut(false), !c.raccourcis_haut), ("En haut", Act::RaccHaut(true), c.raccourcis_haut)]);
            d.t("Raccourcis", X, 410., 16., true, TXT);
            let lt = d.l("Raccourcis", 16., true);
            d.ecrit(&tr("{} sur 4").replace("{}", &c.raccourcis.len().to_string()), X + lt + 12., 410., 13., false, GRIS, s);
            let lw = (W - 16.) / 3.;
            for (i, r) in RACC.iter().enumerate() {
                let (x, y) = (X + (i % 3) as f32 * (lw + 8.), 430. + (i / 3) as f32 * 43.);
                let (a, on) = (Act::Racc(i as u8), c.raccourcis.iter().any(|q| q == r.0));
                d.b(x, y, lw, 38., 11., if on { d.acc } else if d.sur(a) { CASE2 } else { CASE });
                d.i(r.1, x + 19., y + 19., 18., if on { d.encre } else { TXT });
                d.t(r.2, x + 34., y + 23.6, 13., false, if on { d.encre } else { TXT });
                d.zone(a, x, y, lw, 38.);
            }
        }
        4 => {
            d.choix("Le volume règle", 84., &[("L'appli qui joue", Act::VolPc(false), !c.vol_pc), ("Tout le PC", Act::VolPc(true), c.vol_pc)]);
            d.t("Avec « L'appli », tu baisses la musique ou la vidéo sans toucher au reste.", X, 146., 13.5, false, GRIS);
            d.t("C'est son volume dans Windows : le curseur d'Apple Music, lui, ne bouge pas.", X, 166., 13.5, false, GRIS);
            d.t("Si l'appli n'a pas de son à elle, Capsody règle le PC et affiche « PC ».", X, 186., 13.5, false, GRIS);
            d.bascule(8, 216.);
            d.t("Pour Apple Music, un clic envoie le titre et l'artiste à la recherche d'Apple,", X, 276., 13.5, false, GRIS);
            d.t("pour trouver la bonne page. Rien n'est envoyé sans clic.", X, 296., 13.5, false, GRIS);
            d.t("Pour une vidéo, ça ramène le navigateur devant, sur le bon onglet si possible.", X, 322., 13.5, false, GRIS);
        }
        5 => {
            let mut y = 72.;
            for i in [10, 12, 13, 9] {
                y += d.bascule(i, y);
            }
            d.t("Couleur des paramètres", X, 272., 14.5, false, TXT);
            for i in 0..=ACCENTS.len() {
                let (nom, q) = ACCENTS.get(i).map(|a| (a.0, a.1)).unwrap_or(("windows", e.windows));
                let (cx, cy) = (X + W - 16. - (ACCENTS.len() - i) as f32 * 38., 267.);
                if c.accent == nom {
                    plein(&mut d.pm, PathBuilder::from_circle(cx * s, cy * s, 16. * s), TXT);
                    plein(&mut d.pm, PathBuilder::from_circle(cx * s, cy * s, 13.5 * s), FOND);
                }
                plein(&mut d.pm, PathBuilder::from_circle(cx * s, cy * s, 11. * s), [q[0], q[1], q[2], 255]);
                d.zone(Act::Accent(i as u8), cx - 18., cy - 18., 36., 36.);
            }
            d.t("La dernière suit la couleur de Windows.", X, 291., 13., false, GRIS);
            let f: Vec<_> = LANGUES.iter().enumerate().map(|(i, l)| (l.1, Act::Langue(i as u8), c.langue == l.0)).collect();
            d.choix("Langue", 304., &f);
            let t = if e.capte { "Appuie sur les touches..." } else if e.clavier.is_empty() { "Choisir" } else { e.clavier };
            let l = [(t, Act::Touche, e.capte || !e.clavier.is_empty()), ("Enlever", Act::SansTouche, false)];
            d.choix("Raccourci pour l'afficher ou la masquer", 344., &l[..if e.capte || e.clavier.is_empty() { 1 } else { 2 }]);
            d.t("Partager ton style", X, 414., 16., true, TXT);
            d.t("Copie le code et envoie-le. Celui qui le colle récupère ton style, pas ta place.", X, 435., 13.5, false, GRIS);
            let w = d.bouton(Act::Copier, "Copier mon style", X, 448., true);
            d.bouton(Act::Coller, "Coller un style", X + w + 10., 448., false);
            d.t("Tes réglages sont gardés sur ce PC, même si tu supprimes le programme.", X, 516., 13.5, false, GRIS);
            let w = d.bouton(Act::Reinit, "Tout réinitialiser", X, 530., false);
            d.bouton(Act::Quitter, "Quitter Capsody", X + w + 10., 530., false);
        }
        7 => {
            let mut y = 78.;
            for (i, (q, r)) in AIDE.iter().enumerate() {
                let (a, on) = (Act::Question(i as u8), e.question == Some(i as u8));
                // On mesure la réponse avant de dessiner le cadre.
                let n = if on {
                    let mut essai = D { pm: Pixmap::new(1, 1)?, z: vec![], textes: vec![], po, e, acc, encre };
                    (essai.para(r, 0., 0., W - 36., GRIS) / 20.).round() + 1.
                } else {
                    0.
                };
                let h = 42. + if on { n * 20. + 8. } else { 0. };
                d.b(X, y, W, h, 12., if d.sur(a) { CASE } else { PANNEAU });
                d.t(q, X + 18., y + 26., 14., on, TXT);
                d.i(if on { "haut" } else { "bas" }, X + W - 24., y + 21., 17., GRIS);
                if on {
                    d.para(r, X + 18., y + 52., W - 36., GRIS);
                }
                d.zone(a, X, y, W, h);
                y += h + 6.;
            }
            d.t("Tu ne trouves pas ? Demande sur GitHub, depuis l'onglet Infos.", X, y + 20., 13.5, false, GRIS);
        }
        _ => {
            d.b(X, 78., W, 96., 18., PANNEAU);
            logo(&mut d.pm, (X + 18.) * s, 96. * s, 60. * s);
            d.ecrit(concat!("Capsody ", env!("CARGO_PKG_VERSION")), X + 96., 121., 18., true, TXT, s);
            d.t("Par tomi_tomeh, code ouvert à tous.", X + 96., 145., 13.5, false, GRIS);
            match e.version {
                Some(v) => {
                    d.ecrit(&tr("La version {} est disponible.").replace("{}", v), X, 212., 15., true, TXT, s);
                    d.bouton(Act::Telecharger, "Voir la nouvelle version", X, 226., true);
                }
                None => {
                    d.t("Mises à jour", X, 212., 15., true, TXT);
                    d.bouton(Act::Verifier, "Vérifier maintenant", X, 226., false);
                }
            }
            d.bascule(11, 282.);
            d.t("Participer", X, 372., 16., true, TXT);
            d.t("Une idée, un défaut ? Écris-le sur GitHub, et vote pour ceux des autres.", X, 394., 13., false, GRIS);
            let lw = (W - 10.) / 2.;
            for (i, (t, p)) in LIENS.iter().enumerate() {
                let (x, y, a) = (X + (i % 2) as f32 * (lw + 10.), 410. + (i / 2) as f32 * 54., Act::Lien(i as u8));
                d.b(x, y, lw, 46., 12., if d.sur(a) { CASE2 } else { CASE });
                d.i(p, x + 25., y + 23., 20., clair(d.acc));
                d.t(t, x + 46., y + 28., 14., false, TXT);
                d.zone(a, x, y, lw, 46.);
            }
        }
    }
    // Rappel discret, visible depuis tous les onglets.
    if let Some(v) = e.version {
        let a = Act::Onglet(6);
        d.b(20., HR - 74., 180., 50., 12., d.acc);
        d.t("Mise à jour", 34., HR - 53., 14., true, d.encre);
        d.ecrit(&tr("Version {}").replace("{}", v), 34., HR - 35., 12.5, false, d.encre, s);
        d.zone(a, 20., HR - 74., 180., 50.);
    }
    if e.confirme {
        // Le fond s'assombrit et plus rien d'autre n'est cliquable.
        d.z.clear();
        d.textes.clear();
        d.b(0., 0., LR, HR, 0., [10, 10, 12, 175]);
        let (w, h) = (400., 178.);
        let (x, y) = ((LR - w) / 2., (HR - h) / 2.);
        d.b(x, y, w, h, 20., [48, 46, 53, 255]);
        d.t("Tout réinitialiser ?", x + 26., y + 44., 19., true, TXT);
        d.para("Ta forme, ta place, tes raccourcis et tes couleurs reviendront comme au premier jour.", x + 26., y + 72., w - 52., GRIS);
        let wa = d.bouton(Act::ReinitNon, "Annuler", x + 26., y + 118., false);
        let (t, bx, a) = ("Réinitialiser", x + 26. + wa + 10., Act::ReinitOui);
        let wb = d.l(t, 14., true) + 34.;
        d.b(bx, y + 118., wb, 40., 12., if d.sur(a) { [224, 82, 78, 255] } else { [205, 62, 60, 255] });
        d.t(t, bx + 17., y + 143., 14., true, TXT);
        d.zone(a, bx, y + 118., wb, 40.);
    } else if !e.message.is_empty() {
        let (fond, bord, p) = match e.ton {
            Ton::Bien => ([30, 66, 48, 255], [92, 196, 134, 255], "coche"),
            Ton::Rate => ([78, 34, 36, 255], [240, 124, 118, 255], "croix"),
            Ton::Info => ([58, 56, 64, 255], [186, 183, 192, 255], "info"),
        };
        let l = d.l(e.message, 14., true) + 58.;
        let (x, y) = (X + (W - l) / 2., HR - 62.);
        d.b(x - 1., y - 1., l + 2., 44., 15., [bord[0], bord[1], bord[2], 110]);
        d.b(x, y, l, 42., 14., fond);
        d.i(p, x + 23., y + 21., 19., bord);
        d.textes.clear();
        d.t(e.message, x + 41., y + 26., 14., true, TXT);
    }
    Some(d)
}

/// Le logo : une gélule claire, sa pochette et ses barres, sur un carré arrondi.
pub fn logo(pm: &mut Pixmap, x: f32, y: f32, t: f32) {
    let u = t / 64.;
    let mut p = Paint { anti_alias: true, ..Default::default() };
    let c = |r, g, b| Color::from_rgba8(r, g, b, 255);
    if let Some(g) = LinearGradient::new(Point::from_xy(x, y), Point::from_xy(x + t, y + t), vec![GradientStop::new(0., c(84, 142, 255)), GradientStop::new(1., c(34, 70, 190))], SpreadMode::Pad, Transform::identity()) {
        p.shader = g;
    }
    if let Some(b) = boite(x, y, t, t, [15. * u; 4]) {
        pm.fill_path(&b, &p, FillRule::Winding, Transform::identity(), None);
    }
    let (nuit, blanc) = ([18, 24, 48, 255], [255; 4]);
    plein(pm, boite(x + 6. * u, y + 19. * u, 52. * u, 26. * u, [13. * u; 4]), blanc);
    plein(pm, PathBuilder::from_circle(x + 19. * u, y + 32. * u, 8.5 * u), nuit);
    for (i, h) in [8., 15., 10.].into_iter().enumerate() {
        plein(pm, boite(x + (34. + i as f32 * 6.5) * u, y + (32. - h / 2.) * u, 4. * u, h * u, [2. * u; 4]), nuit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toutes_les_zones_tiennent_dans_la_fenetre() {
        let po = Polices::new();
        let m = demo();
        for forme in ["carte", "gelule", "languette"] {
            for n in 0..5 {
                let ec = vec![(2560, 1440, true); n];
                for o in 0..8 {
                    let c = Cfg { forme: forme.into(), ..Default::default() };
                    let (pm, z) = dessine_reglages(&Etat { cfg: &c, media: &m, onglet: o, survol: None, ecrans: &ec, ecran: 0, auto: false, bureau: true, demarrer: false, message: "Test", ton: Ton::Bien, clavier: "Ctrl + F8", capte: n == 1, question: Some(7), confirme: n == 2, s: 1.25, windows: [0, 60, 90], version: Some("9.9.9") }, &po).unwrap();
                    for (a, r) in z {
                        assert!(r[0] >= 0. && r[1] >= 0. && r[0] + r[2] <= pm.width() as f32 && r[1] + r[3] <= pm.height() as f32, "{a:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn aucun_texte_ne_se_chevauche_ni_ne_deborde() {
        let po = Polices::new();
        let m = demo();
        let ec = [(2560, 1440, true), (1920, 1080, false), (1920, 1080, false), (3840, 2160, false)];
        for (o, n, q, v) in (0..8).flat_map(|o| (1..5).flat_map(move |n| (0..9).flat_map(move |q| [None, Some("10.10.10")].map(move |v| (o, n, q, v))))) {
            for (forme, fond) in [("carte", "verre"), ("gelule", "noire")] {
                let c = Cfg { forme: forme.into(), fond: fond.into(), place: "k".into(), ..Default::default() };
                let e = Etat { cfg: &c, media: &m, onglet: o, survol: None, ecrans: &ec[..n], ecran: 0, auto: false, bureau: true, demarrer: false, message: "", ton: Ton::Info, clavier: ["", "Ctrl + Alt + Maj + PAGE SUIVANTE"][n % 2], capte: false, question: (q < 8).then_some(q), confirme: false, s: 1., windows: [0, 60, 90], version: v };
                let d = dessine(&e, &po).unwrap();
                for (i, (t, a)) in d.textes.iter().enumerate() {
                    assert!(a[0] + a[2] <= LR - 14. && a[1] + a[3] <= HR - 8., "déborde, onglet {o} : {t}");
                    for (u, b) in &d.textes[i + 1..] {
                        let touche = a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3];
                        assert!(!touche, "onglet {o}, {n} écrans : « {t} » sur « {u} »");
                    }
                }
                if o != 7 && q > 0 {
                    break;
                }
            }
        }
    }
    #[test]
    fn tout_est_traduit_et_tient_en_anglais() {
        crate::langue::anglais(true);
        let po = Polices::new();
        let ec = [(2560, 1440, true), (1920, 1080, false), (1920, 1080, false)];
        for o in 0..8 {
            for q in 0..8 {
                for (forme, fond, survol, n, confirme) in [("carte", "verre", true, 1, false), ("gelule", "noire", false, 3, false), ("languette", "verre", true, 2, true)] {
                    for v in [None, Some("10.10.10")] {
                        let c = Cfg { forme: forme.into(), fond: fond.into(), survol, ..Default::default() };
                        let e = Etat { cfg: &c, media: &demo(), onglet: o, survol: None, ecrans: &ec[..n], ecran: 0, auto: false, bureau: true, demarrer: false, message: "Code copié", ton: Ton::Info, clavier: "", capte: confirme, question: Some(q), confirme, s: 1., windows: [0, 60, 90], version: v };
                        let e = if confirme { e } else { Etat { message: "", ..e } };
                        let d = dessine(&e, &po).unwrap();
                        for (i, (t, a)) in d.textes.iter().enumerate() {
                            assert!(a[0] + a[2] <= LR - 14. && a[1] + a[3] <= HR - 8., "déborde, onglet {o} : {t}");
                            for (u, b) in &d.textes[i + 1..] {
                                assert!(!(a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]), "onglet {o} : « {t} » sur « {u} »");
                            }
                        }
                    }
                }
            }
        }
        crate::langue::MANQUE.with(|m| assert!(m.borrow().is_empty(), "à traduire : {:?}", m.borrow()));
        crate::langue::anglais(false);
    }
}
