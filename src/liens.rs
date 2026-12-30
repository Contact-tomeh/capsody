//! Choix de la bonne page dans les résultats de recherche d'Apple.
use crate::ui::Media;

pub fn lien_dans(txt: &str, m: &Media) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(txt).ok()?;
    let bas = |s: &str| s.to_lowercase();
    let c = |r: &serde_json::Value, k: &str| bas(r[k].as_str().unwrap_or(""));
    let (t, a, al) = (bas(&m.titre), bas(&m.artiste), bas(&m.album));
    let r: Vec<_> = v["results"].as_array()?.iter().filter(|r| {
        let n = c(r, "artistName");
        !n.is_empty() && (a.contains(&n) || n.contains(&a))
    }).collect();
    let meme = |r: &&&serde_json::Value| c(r, "trackName") == t;
    let choix = r.iter().find(|r| meme(r) && !al.is_empty() && c(r, "collectionName") == al).or_else(|| r.iter().find(meme))?;
    let u = choix["trackViewUrl"].as_str()?;
    let ok = ["https://music.apple.com/", "https://itunes.apple.com/"].iter().any(|p| u.starts_with(p)) && u.bytes().all(|b| b.is_ascii_graphic() && b != b'"');
    ok.then(|| u.to_string())
}

/// Même règle que dans Camerist : on compare les trois premiers nombres.
pub fn plus_recent(a: &str, b: &str) -> bool {
    let n = |v: &str| -> Vec<u32> { v.trim_start_matches('v').split(['.', '-']).map(|x| x.parse().unwrap_or(0)).chain([0, 0, 0]).take(3).collect() };
    n(a) > n(b)
}
/// Lit la réponse de GitHub : numéro de version et page à ouvrir.
pub fn version_dans(txt: &str, depot: &str) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(txt).ok()?;
    let tag = v["tag_name"].as_str()?.trim_start_matches('v');
    let url = v["html_url"].as_str()?;
    let bon = !tag.is_empty() && tag.len() < 20 && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    let chez_nous = url.to_lowercase().starts_with(&format!("{}/releases/", depot.to_lowercase())) && url.bytes().all(|b| b.is_ascii_graphic());
    (bon && chez_nous).then(|| (tag.into(), url.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert!(plus_recent("v0.10.0", "0.9.9") && plus_recent("1.0", "0.9.9"));
        assert!(!plus_recent("0.3.0", "0.3.0") && !plus_recent("v0.2.9", "0.3.0") && !plus_recent("nimporte", "0.3.0"));
        let d = "https://github.com/Contact-tomeh/capsody";
        assert_eq!(version_dans(r#"{"tag_name":"v0.4.0","html_url":"https://github.com/contact-tomeh/Capsody/releases/tag/v0.4.0"}"#, d).unwrap().0, "0.4.0");
        assert!(version_dans(r#"{"tag_name":"v0.4.0","html_url":"https://ailleurs.com/releases/tag/v0.4.0"}"#, d).is_none());
    }
    #[test]
    fn ne_garde_que_le_bon_morceau() {
        let t = r#"{"results":[
          {"trackName":"Sel","artistName":"Quelqu'un d'autre","collectionName":"X","trackViewUrl":"https://music.apple.com/fr/album/x/1?i=9","artistViewUrl":"https://music.apple.com/fr/artist/z/9","collectionViewUrl":"https://music.apple.com/fr/album/x/1?i=9"},
          {"trackName":"Sel","artistName":"Nora Vell","collectionName":"Live","trackViewUrl":"https://music.apple.com/fr/album/live/2?i=20","artistViewUrl":"https://music.apple.com/fr/artist/nora/7","collectionViewUrl":"https://music.apple.com/fr/album/live/2?i=20"},
          {"trackName":"Sel","artistName":"Nora Vell","collectionName":"Marée basse","trackViewUrl":"https://music.apple.com/fr/album/maree/3?i=30","artistViewUrl":"https://music.apple.com/fr/artist/nora/7","collectionViewUrl":"https://music.apple.com/fr/album/maree/3?i=30"}]}"#;
        let m = Media { titre: "Sel".into(), artiste: "Nora Vell".into(), album: "Marée basse".into(), ..Default::default() };
        assert_eq!(lien_dans(t, &m).unwrap(), "https://music.apple.com/fr/album/maree/3?i=30");
        assert!(lien_dans(t, &Media { titre: "Autre".into(), ..m.clone() }).is_none());
        assert!(lien_dans(&t.replace("https://music.apple.com", "file://c"), &m).is_none());
        assert!(lien_dans("pas du json", &m).is_none());
    }
}
