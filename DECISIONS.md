# Décisions techniques

1. **Rust uniquement à l'exécution**, conformément à la dernière instruction. Même technologie graphique que PDFinator.
2. **Wordcraft 0.9 figé**, plutôt qu'un nouvel éditeur ou une simulation de pages. Son interface complète n'est pas présentée à l'élève.
3. **Sauvegarde ODT complète** : paquet ODF standard avec état natif privé versionné et contrôle des parties publiques. Les modifications externes priment sur un état périmé. `.ecr` reste le format de récupération et des anciens projets.
4. **Encadrés dans le flux** : tableaux d'une cellule, avec titre et contenu modifiables. Pas de rectangle superposé.
5. **En-tête scolaire dans le corps** : présent sur la première page ; pas un en-tête courant dupliqué. Métadonnées fixées à la création, chapitre et type de travail modifiables.
6. **Organisator facultatif** : lire le manifeste `.organisator/space.json` version 1, ne pas inventer une arborescence. Matière + Cours/Exercices/Évaluations. Validation des chemins, pas de remplacement d'un autre cours.
7. **OCR Windows en première implémentation** : réutilisation de l'approche locale PDFinator. Ni téléchargement silencieux, ni promesse sur les formules.
8. **Charte PDFinator bleu/encre**, avec 91 pictogrammes vectoriels originaux adaptés aux références fournies. L'interface, la barre des tâches et l'installeur utilisent le livre blanc sur orb bleu demandé. L'ancienne identité bordeaux reste dans les ressources historiques de la suite.
9. **Distribution 0.6.0 de développement** : ZIP portable, installeur et ressources graphiques ; leur existence ne prouve pas une validation sur une autre machine sans Python.
10. **Adaptation ODT nécessaire** : le convertisseur Wordcraft 0.9 omet les équations. L'adaptateur Écrinator travaille sur une copie, ajoute un objet MathML ODF et un rendu de secours ; le `.ecr` reste la source éditable. Les figures et graphiques vectoriels sont refusés en ODT plutôt que supprimés silencieusement, en attendant une conversion dédiée. Une ouverture réelle dans LibreOffice reste indispensable avant de qualifier la fidélité de cet export.
11. **Pas d'onglets document décoratifs** : les onglets fonctionnels du ruban reprennent les catégories des références. La version 0.6 ajoute de vrais onglets de documents, indépendants des catégories du ruban. Le panneau Pages affiche des rendus réels, pas des images de démonstration.
12. **Distribution sans données personnelles** : le ZIP portable contient une liste fermée de quatre fichiers. Le dossier `data` créé par une utilisation antérieure n'entre jamais dans une nouvelle archive.
13. **Place à la feuille** : deux rangées de commandes, 98 pixels logiques au total ; outils de matière repliés par défaut. Les commandes moins fréquentes restent accessibles dans Insérer, Page et le menu « … ». Les boutons sont natifs egui avec libellés accessibles, raccourcis et indication de focus.
14. **Une illustration par matière** : 13 créations distinctes ImageGen avec objets et palettes propres, originaux et consignes conservés. Préparation proportionnelle 512 × 256 pendant la compilation ; seuls le média de la matière choisie et le motif panoramique léger entrent dans un nouveau document.
15. **Bandeau facultatif et chapitre intégré** : plus de titre scolaire imposé dans le corps. Page blanche reste vide ; l'option Bandeau permet aussi de masquer celui d'une matière. Normal et la gomme effacent réellement les propriétés directes. Les anciens documents natifs sont modernisés de façon annulable, sans enregistrement silencieux.

Sources : https://github.com/storytold/wordcraft/tree/v0.9.0 ; code local PDFinator et Organisator. Voir `vendor/wordcraft/LICENSE-*`, `NOTICE`, `ATTRIBUTION.md` pour les licences amont.

16. **Arrondis réels dans le document** : petite extension locale, documentée dans `vendor/wordcraft/ECRINATOR-PATCHES.md`, du modèle de tableau et de la liste de dessin partagée. Les blocs conservent contenu, pagination et annulation natifs. PDF et écran utilisent le même arrondi ; ODT/DOCX conservent un tableau éditable à angles droits.
17. **Même vocabulaire visuel partout** : `pedagogy.rs` définit les modèles pastel et leur icône. Les pictogrammes sont intégrés au titre éditable du bloc. Les fenêtres Bandeau/Encadré ont un aperçu et des actions hors de la zone défilante ; pas de bouton Appliquer rogné en petite fenêtre.

18. **Bandeau pleine largeur et couleur par matière** : tableau flottant natif Wordcraft ancré au bord supérieur de la première page, avec exclusion du corps. Fond pastel distinct sous un motif ImageGen commun et translucide. Le PDF utilise ce même rendu ; ODT utilise un tableau dans les marges, avec texte et palette conservés, sans promettre ce positionnement.
19. **Vrais onglets de documents** : une instance complète du moteur, des canaux et une récupération par onglet. Aucune sérialisation lors d’un changement ; la sélection et l’annulation sont conservées. Limite explicite de 32 pour maîtriser les ressources. Les sauvegardes restent liées au document source ; fermer/quitter protège chaque document modifié.
20. **Cursive et suppression explicite** : le libellé Cursive désigne Borel sans renommer les fichiers de police ou leurs notices. La poubelle supprime un encadré avec son contenu en une étape annulable ; la commande antérieure de retrait du seul cadre reste disponible.

21. **Dernier ajustement du bandeau** : des zones transparentes autour de l’illustration et du panneau arrondi remplacent le rectangle plein. Motif IA v2 à alpha préservé. « Chapitre : » contient une liste de numéros native sans texte derrière ; les anciens titres ne sont pas détruits, ils restent dans les métadonnées. Cases scolaires en vecteur avec clic sur leur libellé.


## 22 — Décor neutre et fonds plus légers

Le motif bleuté commun teintait visuellement les matières. Il est remplacé par un décor nacré neutre à transparence réelle (v3), généré puis embarqué à la compilation. Les fonds utilisent 10 % de couleur de matière, le motif une opacité de 55 %. Le bandeau passe à la signature v6 afin de proposer la migration des documents existants sans perdre les contenus. Les contours des nouveaux encadrés sont adoucis ; les styles personnalisés existants restent conservés.


## 23 — Bandeau continu, titre facultatif et outils simplifiés

La demande du 23 octobre remplace le panneau décalé par un fond de matière pleine largeur. Le titre est rétabli comme paragraphe natif séparé et facultatif, sans texte forcé après le chapitre. Les 13 illustrations générées restent distinctes. Le + suit le dernier onglet. Les outils mathématiques utilisent un véritable aperçu Wordcraft avec champs séparés et une barre de fraction proportionnée. Le voile est réduit et la désactivation des interactions ne décolore plus le document. Version distribuée 0.6.1 pour distinguer ce rendu des paquets 0.6.0.

## 24 — Treize panoramas et composition de bandeau fixe, 24 octobre 2026

La demande remplace le motif partagé par 13 fonds ImageGen distincts. Les PNG sources sont conservés ; le build embarque des JPEG proportionnels à qualité 88 et largeur maximale 1800 pixels. Le recadrage de présentation est enregistré séparément et non destructif. La hauteur minimale du bandeau est 136 points et le texte natif occupe la zone calme, après une colonne décorative.

geometry_locked protège les tables de modèle de premier niveau contre les déplacements, suppressions et mutations de structure ; le texte et les contrôles restent éditables. Les cibles de souris excluent cette table afin que les poignées disparaissent. Les échanges ODT/DOCX conservent une illustration explicite et les champs plutôt que d’annoncer la préservation d’un fond que les écrivains actuels ne sérialisent pas.

Le plus typographique des onglets est remplacé par un dessin vectoriel centré dans un bouton arrondi, avec focus clavier et nom accessible. La rangée d’onglets passe à 38 pixels logiques.


## Évolution 0.8.0

Les nouveaux enregistrements utilisent ODT, avec une partie privée Ecrinator/document.json contenant l’enveloppe native versionnée. odt_project.rs compare les CRC/tailles des parties publiques : une modification externe invalide l’ancien état natif et laisse la priorité au contenu ODF. Ce contrôle détecte des changements et ne constitue pas une authentification. Le paquet est écrit neuf en une seule archive finale ; new_append a été écarté après un échec d’ouverture dans LibreOffice 26.2.6.2, reproduit puis corrigé.

odt_design.rs enrichit uniquement notre copie exportée avec un fond de tableau ODF 1.3 et des styles de cellules pour les encadrés. Référence : https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part3-schema.html (§17.3, §17.15, §17.18). Les textes et tableaux restent éditables dans Writer. Les figures/frises/graphiques ont un PNG de remplacement haute résolution ; les formules gardent MathML. Le modèle natif reste modifiable dans Écrinator à la réouverture de son ODT inchangé. Pagination et polices peuvent différer dans un autre logiciel.

timeline.rs conserve un modèle versionné dans Graphic.app_data et produit des formes/textes vectoriels pour l’éditeur et le PDF. La frise assume un espacement régulier, explicitement indiqué. library.rs lit le catalogue JSON embarqué et des images incluses à la compilation ; aucune requête réseau ne part de l’application. Les téléchargements, auteurs, licences et empreintes sont documentés par fichier. L’image insérée et son crédit forment une seule opération annulable.

Le titre de matière reste du texte Noto Serif gras italique, pour conserver sélection et accessibilité. Le bandeau occupe 100 points. Les contrôles ecr.work-kind constituent un groupe exclusif ; School conserve les trois booléens historiques pour relire les anciens fichiers et les normalise avant sauvegarde.


## Version 0.9.0

- Bandeau : `TableProps.content_locked` optionnel, protection par le moteur et la souris ; seules les commandes de chapitre et de type sont admises sur la page.
- Classement : écriture atomique + relecture + contrôle de la source avant retrait. Les collisions réservent un autre nom.
- Bibliothèque : pack ZIP de données externe et borné, SHA-256 par ressource, 19 images de secours embarquées, cache de 96 miniatures et pagination de 24.
- Sources : propriétés personnalisées du document indexées par empreinte d’image. Menu contextuel injecté par un service UI facultatif, sans dépendance du moteur envers Écrinator. Les propriétés standard ODT et les métadonnées PDF conservent les crédits hors page.

Compilation Windows 0.9 : optimisation de niveau 1 pour le seul paquet hôte ecrinator ; les dépendances Wordcraft (composition, rendu, édition et exports) gardent le niveau 3 du profil release. La validation porte sur cet exécutable précis. Les outils Python sont réservés au développement des ressources et ne sont pas embarqués dans l’application.



## 0.10 — bibliothèque légère et commandes de fenêtre
Les boutons de fenêtre peignent explicitement leur fond au survol et à l’appui, avec une croix blanche sur rouge pour Fermer. Les noms accessibles et infobulles sont conservés.
La bibliothèque recommandée privilégie des PNG monochromes compactés depuis des sources SVG, avec empreintes et licences par fichier. Les 1 203 figures de la version 0.9 restent conservées dans leur archive ; elles ne sont plus toutes embarquées dans la distribution légère. OpenMoji est un jeu de pictogrammes, distinct des schémas scientifiques.
La création Organisator ne remplace jamais un dossier existant ; le manifeste est écrit en dernier. Les tests créent uniquement des espaces temporaires du dépôt.


## 0.11 — bibliothèque entièrement embarquée
Le fichier compagnon était une cause d’images absentes lorsque seul l’exécutable était déplacé. Les 6 086 PNG et miniatures sont maintenant embarqués. Les sources SVG et licences restent dans une archive de ressources facultative. Le test de distribution vérifie explicitement une copie de l’exécutable seul dans un dossier neuf.
Le contenu cartographique détaillé est séparé des supports essentiels dans la navigation. Les fonds historiques sont datés d’après leurs fichiers sources ; les cartes actuelles restent désignées comme actuelles ou géographiques. Chaque fichier conserve son auteur, ses transformations et sa licence.
Une association Organisator introuvable ne doit pas bloquer la récupération locale ni produire une alerte à chaque saisie. Le classement est mis en pause, l’ancien chemin est conservé pour réparation et Classer propose choisir/créer/enregistrer ailleurs. Les conflits réels de documents conservent leurs protections et messages d’erreur.


## 0.18.0 — Scratch et points communs

Scratch utilise des modèles SVG produits par scratchblocks3.7.1 (MIT, icônes Apache) et une petite table de commandes françaises écrite pour le générateur. Pas de dépendance scratch-l10n. Le SVG est rasterisé localement avec resvg + Arial installé ; l’aperçu travaille sur un thread, et les crédits suivent les images. La structure des pièces est conservée dans l’état natif ODT ; le format ODF standard garde un PNG haute résolution. L’outil ne prétend pas exécuter ni valider un algorithme Scratch.

Les sommets fusionnés sont des liens explicites entre deux figures ; le déplacement et le renommage se propagent si les contraintes restent valides. Le modèle natif reste rétrocompatible via champs serde par défaut. Les commandes appliquées sont annulables.


## 2026-11-01 — saisie des supports de calcul et atelier Scratch

Les supports restent de vrais tableaux éditables. Une couche de commandes locale intercepte les chiffres uniquement dans les cases simples d’opération et de conversion lorsque le canevas a le focus. Elle avance le curseur, préserve la présentation et les annulations ; elle ne calcule aucune réponse. Abaisser recopie explicitement un chiffre du dividende dans sa colonne. Les nouvelles divisions réservent les colonnes de signes, les anciennes gardent leurs coordonnées. La conversion refuse de supprimer un groupe rempli.

Scratch stocke des modèles, paramètres et positions ; les champs blancs proviennent des bornes des SVG d’origine. Les PNG incorporés permettent la bibliothèque hors ligne, et le rendu final conserve les positions dans l’ODT/PDF. Aucun moteur d’exécution ni navigateur à l’exécution. Les bulles de proportionnalité haut/bas dérivent d’une seule position afin de rester symétriques.

Le contrôle visuel dans LibreOffice a révélé que les opérations échappaient au traitement ODT des styles mathématiques. Elles sont maintenant incluses pour conserver largeur, potence et bordures de chaque case ; un test d’export vérifie ce contrat.


## 2026-11-01 — accrochage et rotation dans les ateliers

Les dépôts Scratch passent par une seule résolution géométrique (Script::landing), utilisée par l’aperçu et par la commande atomique de placement. Les rectangles des corps sont séparés ; seule la zone de connexion de7px s’emboîte. Les objets ne sont pas exécutés.

Le magnétisme des points est indépendant du quadrillage : au relâchement, un rapprochement crée un lien enregistré. Les noms du point commun sont choisis sans doubler un nom dans la même figure. Les coordonnées sont comparées avec tolérance et les liens se propagent à partir de la figure active. Une édition incompatible avec plusieurs contraintes est refusée.

La rotation transforme rigidement les coordonnées, sans changer d’échelle ni les codages ; le pivot est un point commun existant, sinon le centre de la figure (centre du cercle pour celui-ci). Une rotation centrale peut recentrer la forme à proximité d’un bord si ses dimensions tiennent dans le canevas. Le glissement des points part de l’état initial et du delta du pointeur ; l’atelier est ancré en haut pour supprimer les décalages de canevas pendant l’interaction.


## 2026-11-01 — bandeau ODT au sommet de la première page

Le bandeau exporté reste un tableau standard et son texte demeure éditable. Sa largeur native est conservée ; les marges latérales négatives du tableau le placent au bord du papier. Un style de première page sans marge supérieure accueille le bandeau à y=0 ; son style suivant reprend les marges normales du document. Les paragraphes du bandeau ont leurs propres espacements et interlignes. Vérification réelle dans LibreOffice en portrait, paysage et sans bandeau, sur deux pages. L’importeur ODF générique de Wordcraft ne restitue pas tous les styles de page ; le format natif incorporé dans l’ODT conserve les informations complètes lors d’une réouverture sans modification externe.


## 2026-11-01 — outils lisibles et virgule sur la frontière des cases

Le seuil Scratch est réduit à14 coordonnées du modèle et les collisions n’imposent plus l’alignement horizontal. Les aperçus sont agrandis jusqu’à180 points. Les libellés des outils utilisent une grille à deux colonnes et un LayoutJob centré sans coupure des mots ; la position du galley est son centre, sans appliquer une deuxième translation de demi-largeur. Un test vérifie les bornes réelles du texte.

La virgule est rattachée au chiffre précédent avec deux tabulations centrées (centre du chiffre et bord de la case) ; elle ne consomme pas de colonne. Les valeurs de conversion peuvent garder un chiffre suivi de sa virgule. Les coordonnées standard des tabulations sont exportées en ODT. Les paragraphes simples des tableaux mathématiques conservent explicitement police, alignement, interligne et espacements, pour éviter la marge inférieure ODF par défaut de8pt qui décalait les cellules avec virgule. Un surplomb droit de4pt évite que Writer repousse la virgule à l’intérieur de la case. La position et la ligne de base sont vérifiées sur des PDF réellement produits par Écrinator et LibreOffice.

L’aimantation sur un segment se déclenche à6points écran au relâchement. Elle préserve les contraintes du modèle et un sommet déjà commun ; dans le cas d’un triangle rectangle attaché par B à l’extrémité du segment, une rotation autour de B peut placer F sur ce segment. Cet accrochage est un placement géométrique, sans contrainte d’incidence persistante ajoutée.
