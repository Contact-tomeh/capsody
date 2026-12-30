<img src="assets/logo.png" width="96" alt="">

# Capsody

Une petite gélule multimédia flottante pour Windows 10 et 11, légère et personnalisable. Elle affiche ce qui joue (Apple Music, Spotify, une vidéo dans le navigateur) et permet de le contrôler sans changer de fenêtre.

![Capsody ouvert en version large, et fermé en trois largeurs](docs/capsody.png)

<sub>Aperçu avec un morceau inventé.</sub>

Version 0.7, en test. Voir le [journal des versions](CHANGELOG.md).

## Utilisation

- Télécharge `capsody.exe` depuis la page [Versions](../../releases) et lance-le. Rien à installer. Une fenêtre explique tout au premier lancement.
- Passe la souris dessus, ou clique, pour l'ouvrir. La roue crantée ouvre les paramètres.
- Molette : volume, de l'appli qui joue ou de tout le PC. Un clic sur le haut-parleur coupe le son.
- Clic sur la pochette ou le titre : ouvre le morceau dans Apple Music, ou ramène le navigateur devant, sur l'onglet qui joue.
- Capsody est masqué ou introuvable ? Relance le programme, ou clique sur son icône près de l'heure.

Apple Music n'autorise pas l'avancement depuis l'extérieur. Capsody déplace donc le curseur de sa fenêtre avec l'outil d'accessibilité de Windows. Apple Music doit être ouvert, et une mise à jour peut casser cette fonction.

Les réglages sont dans `%APPDATA%\Capsody\reglages.json`.

Pour l'essayer sans musique : `capsody.exe --demo`

## Aide

Ta question n'est pas dans la liste ? Va voir les [questions-réponses](../../discussions/categories/q-a).

**Je ne vois plus Capsody, où est-il ?**

Relance le programme, ou clique sur son icône près de l'heure. Elle est parfois rangée derrière la petite flèche. S'il disparaît avec la barre des tâches, ça se règle dans Place.

**Où ranger le fichier capsody.exe ?**

Dans un dossier qui ne bougera pas, par exemple Documents, puis Capsody. Si tu le déplaces, relance-le une fois : le démarrage et les raccourcis suivront.

**Ma musique joue, mais rien ne s'affiche**

Capsody montre ce que l'appli annonce à Windows. Relance l'appli, puis essaie avec une vidéo. Si la vidéo s'affiche, c'est l'appli qui n'annonce rien.

**Je n'arrive pas à avancer dans Apple Music**

Sa fenêtre doit être ouverte, même réduite. Capsody déplace son curseur à ta place, et une mise à jour d'Apple Music peut casser cette astuce. Si ça arrive, signale-le dans Infos.

**Le volume d'Apple Music ne bouge pas à l'écran**

C'est normal. Capsody règle le volume de l'appli dans Windows, et les deux se cumulent. Avec 100 % d'un côté et 50 % de l'autre, tu entends 50 %.

**Ça prend de la place en jeu ou en film**

Active « Se cache en plein écran » dans Place. Pour alléger encore, le mode perf dans Général coupe les animations.

**Est-ce que Capsody envoie mes données ?**

Non. Il contacte Apple quand tu cliques sur un morceau Apple Music, pour trouver sa page, et GitHub pour les mises à jour. Les deux se coupent, dans Son et liens et dans Infos.

**Comment garder mon style, ou désinstaller ?**

Tes réglages restent sur ce PC même sans le fichier. Pour les garder ailleurs, colle ton code de style dans une note. Pour désinstaller, coupe le démarrage et les raccourcis dans Général, quitte, puis supprime le fichier.

## Compiler

Il faut Rust : https://rustup.rs

    cargo build --release

Le programme arrive dans `target\release\capsody.exe`.

- `src/ui.rs` : le dessin, sans aucun appel à Windows (`cargo test` le vérifie)
- `src/regl.rs` : le dessin de la fenêtre de paramètres
- `src/liens.rs` : choix de la bonne page Apple Music
- `src/media.rs` : lecture en cours, volume, micro
- `src/win.rs` : fenêtre, écrans, barre des tâches, menu

## Vie privée

Capsody ne se connecte que dans deux cas, et les deux se coupent dans les paramètres :

- quand tu cliques sur un morceau Apple Music, le titre et l'artiste sont envoyés à la recherche d'Apple pour trouver la page
- toutes les 6 heures, elle demande à GitHub s'il existe une nouvelle version

## Participer

Une question ? Pose-la dans les [questions-réponses](../../discussions/categories/q-a), tout le monde peut y répondre.

Une idée ou un problème ? Ouvre un [ticket](../../issues/new/choose). Pour appuyer celui de quelqu'un d'autre, mets-lui un pouce : les plus demandés passent en premier.

Le projet n'est pas affilié à Apple.

La police Inter est fournie sous licence SIL Open Font License, voir `assets/LICENCE-Inter.txt`.

## Licence

MIT, voir [LICENSE](LICENSE). Les bibliothèques utilisées et leurs licences sont dans `LICENCES-TIERS.txt`.
