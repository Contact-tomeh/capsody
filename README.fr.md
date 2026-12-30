# Capsody

![Capsody ouvert en version large, et une petite gélule dans la barre des tâches de Windows](docs/capsody-fr.png)

**Une gélule musicale flottante pour Windows, dans l'esprit de celle de l'iPhone.**

Capsody affiche ce qui joue sur ton PC et te laisse le contrôler sans quitter ce que tu fais. Il marche avec Apple Music, Spotify et les vidéos du navigateur, se pose sur n'importe quel écran, sur n'importe quel bord ou dans la barre des tâches, et se personnalise jusqu'à l'arrondi des coins. Un seul petit fichier, rien à installer.

[English version](README.md)

![Démo : la gélule s'ouvre sous la souris, le volume se déplie, puis elle se referme](docs/demo-fr.gif)

<sub>Images faites avec le moteur de dessin de l'appli, des morceaux inventés et un bureau dessiné.</sub>

## Ce que ça fait

- Titre, artiste, album, pochette et avancement de ce qui joue : Apple Music, Spotify, YouTube et toute appli qui utilise les commandes multimédia de Windows
- Lecture, pause, précédent, suivant et avance dans le morceau, y compris dans Apple Music
- Volume de l'appli qui joue ou de tout le PC, au curseur ou à la molette
- Deux versions ouvertes : compacte, ou large avec grande pochette, aléatoire et répétition
- Jusqu'à quatre raccourcis parmi dix : micro, capture d'écran, bureau, verrouillage, réglages rapides, notifications, presse-papiers, fichiers, fenêtres, emojis
- Un clic sur la pochette ou le titre ouvre le morceau dans Apple Music, ou ramène à l'onglet de ta vidéo
- Huit places par écran, plus la barre des tâches, avec plusieurs écrans
- S'adapte aux barres des tâches de Windows 10 et 11, centrées ou à gauche, masquées ou non
- Un raccourci clavier au choix pour l'afficher ou la masquer, même par-dessus un jeu en fenêtre sans bordure
- Peut se cacher quand rien ne joue, et revenir avec le son
- Se cache dans les jeux et les films en plein écran, et a un mode perf sans animation
- Français et anglais, selon la langue de Windows

## À ton goût

La gélule prend la couleur de la pochette, ou reste noire.

![Quatre morceaux, quatre couleurs](docs/covers-fr.png)

Gélule, carte ou languette, large ou réduite à la seule pochette, sur le côté ou dans la barre des tâches.

![Les formes : gélule, carte, noire, étroite, ronde, verticale et languette](docs/shapes.png)

Forme, taille, largeur, arrondi, opacité, ombre, animation, contenu et raccourcis se règlent dans les paramètres, avec un aperçu.

![Les paramètres : apparence et place](docs/settings-fr.png)

### Partager ton style

Dans **Général**, **Copier mon style** donne un code court, du genre `V1.eyJz...`. Celui qui le colle prend ton look et garde sa place et son écran.

## Installation

1. Télécharge `capsody.exe` depuis la page [Releases](../../releases).
2. Mets-le dans un dossier qui ne bougera pas, par exemple `Documents\Capsody`.
3. Lance-le. Une petite fenêtre explique comment il marche.

Windows peut afficher un avertissement parce que le programme n'est pas signé : clique sur **Informations complémentaires**, puis **Exécuter quand même**.

Il faut Windows 10 ou 11, en 64 bits. **Rien d'autre, pas même Rust**, qui ne sert qu'à ceux qui veulent modifier le code.

Les réglages sont dans `%APPDATA%\Capsody`. Pour désinstaller, coupe le démarrage et les raccourcis dans **Général**, quitte Capsody, puis supprime le fichier et ce dossier.

## Vie privée

Capsody n'a ni compte, ni suivi, ni serveur. Il ne récupère rien et tout reste sur ton PC. Il ne se connecte à internet que dans deux cas, et les deux se coupent :

| Quand | Vers | Ce qui est envoyé |
| --- | --- | --- |
| Tu cliques sur un morceau qui joue dans Apple Music | La recherche publique d'Apple | Le titre et l'artiste, pour trouver la page |
| Toutes les 6 heures | GitHub | Une demande du dernier numéro de version, rien sur toi |

Le code est ouvert, donc tout le monde peut vérifier.

## Aide

L'onglet **Aide** de l'appli répond aux questions courantes. Pour le reste :

- une question : les [questions-réponses](https://github.com/Contact-tomeh/capsody/discussions/categories/q-a)
- un bug ou une idée : [ouvre un ticket](https://github.com/Contact-tomeh/capsody/issues/new/choose), en français ou en anglais
- un problème de sécurité : en privé, voir [SECURITY.md](SECURITY.md)

## Soutenir le projet

Capsody est gratuit et le restera. Si tu t'en sers tous les jours, tu peux soutenir son développement :

[![Me soutenir sur Ko-fi](https://img.shields.io/badge/Ko--fi-Me%20soutenir-3d7af5?logo=kofi&logoColor=white)](https://ko-fi.com/tomehdev)
[![Donner sur Liberapay](https://img.shields.io/badge/Liberapay-Donner-3d7af5?logo=liberapay&logoColor=white)](https://liberapay.com/TomehDev/)

## Crédits et licence

Fait par [Contact-tomeh](https://github.com/Contact-tomeh), avec l'aide de [Claude](https://claude.ai) d'Anthropic. Licence [MIT](LICENSE). Capsody n'est affilié ni à Apple, ni à Spotify, ni à Microsoft.
