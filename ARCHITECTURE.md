# Architecture Écrinator Rust

État : architecture implémentée de la version de développement 0.9.0, 24 octobre 2026. Le code Python existant et les autres applications sont conservés.

## Moteur et interface

Wordcraft **0.9.0**, tag `v0.9.0`, commit `2e6db0bd88795e80375176c01665cff7dbe2b057`, est figé dans `vendor/wordcraft`. Son modèle `Document`, ses commandes `Session`, sa composition A4, ses objets mathématiques, son rendu et ses convertisseurs sont utilisés directement. L'interface Écrinator utilise egui/eframe 0.36 comme PDFinator ; PySide6 et Python sont abandonnés conformément à la demande finale. La surface d'édition Wordcraft conserve la sélection, l'IME, le presse-papiers, l'accessibilité AccessKit, les tableaux et le curseur. Le ruban scolaire est propre à Écrinator. Aucune connexion réseau à l'exécution.

La pagination provient de `wordcraft-layout`, en points typographiques avec des sections A4 ; aucune découpe artificielle de zones de texte. Le PDF est issu du même modèle et du moteur Wordcraft. Les limites amont de coupure des gros objets et les écarts ODT doivent rester documentés.

## Répartition

Extension locale 0.5 : `TableProps.corner_radius` et une adaptation limitée de la liste de dessin Wordcraft rendent les surfaces arrondies des tableaux uniformes à une ligne. Composition, édition, sélection et objets restent natifs. La même décoration est utilisée à l'écran, dans le PDF et dans les vignettes, y compris après un saut de page. Aucun rectangle extérieur superposé ni rasterisation du texte. ODT et DOCX gardent des tableaux éditables à angles droits. Liste exacte des fichiers modifiés : `vendor/wordcraft/ECRINATOR-PATCHES.md`.

- `core` : métadonnées scolaires, modèles de matières, création d'un vrai document.
- `blocks` : encadrés pédagogiques structurés, commandes annulables.
- `pedagogy` : couleurs, accents et pictogrammes communs aux encadrés du document et à leurs outils. Le script de construction rend les SVG originaux en PNG transparents pour les objets image du moteur ; le texte n'est jamais transformé en image.
- `storage` : enveloppe native `.ecr` versionnée contenant le Document complet, écritures atomiques et récupération.
- `integrations` : contrat Organisator v1, validation des espaces et destination explicite.
- `ocr` : reconnaissance Windows locale réutilisant l'approche PDFinator ; aperçu corrigible.
- `ui` : fenêtre, deux barres compactes (`ribbon`), commandes de matières (`subject_actions`), dialogues (`dialogs`), aperçus (`pages`), tâches en arrière-plan (`tasks`) et édition Wordcraft.
- `exporters` : exports Wordcraft, adaptation explicite des équations ODT avec objet MathML et image de secours.
- `verification` : documents de contrôle réalistes, export, reprise et reconnaissance OCR depuis l'exécutable distribué.
- `diagnostics` : journal technique local borné et rapport des paniques.
- `school_icons` / `subjects` / `assets` : 91 pictogrammes vectoriels, identité Écrinator et 13 illustrations IA distinctes. Les originaux restent dans `assets/subjects` ; `build.rs` crée des PNG transparents 512 × 256 proportionnés, incorporés par matière. Aucun traitement d'image ni service IA requis à l'exécution.
- `tests` : sauvegarde, reprise, encadrés, pagination, exports et intégration dans des répertoires temporaires.
- `scripts` : construction et distribution Windows ; aucune installation Python nécessaire à l'exécution.

## Documents et sécurité

Le `.ecr` est un JSON UTF-8 versionné : version d'enveloppe, métadonnées et document Wordcraft sérialisé. Les médias incorporés dans le modèle ne dépendent pas de leurs fichiers d'origine. La sauvegarde remplace le fichier par un temporaire créé dans son répertoire ; un échec conserve l'original. Les sauvegardes ne déclarent le document enregistré que si la révision correspond encore. La récupération garde un instantané indépendant, y compris pour un document jamais nommé. Aucun import ni export ne doit écraser silencieusement l'original.

Les en-têtes sont de vrais tableaux flottants de première page (tableau + paragraphes), protégés sur la page et imprimables. Seuls les contrôles Chapitre et type restent manipulables dans le texte. Le moteur Wordcraft les ancre à la page (x=0, y=0), sur 595,276 points ; sa zone d’exclusion repousse le corps sous le bandeau sans supprimer les marges des autres pages. Un fond pastel propre à chaque matière reste visible sous le motif ImageGen à 22 % d’opacité. L’export ODT transforme seulement sa copie en tableau dans les marges imprimables. Date et heure sont des valeurs fixes. Les données scolaires et le type de travail pilotent la destination Organisator ; l'activation du rangement est explicite. Le moteur garde l'historique des modifications de contenu.

Les trois cases scolaires sont des contrôles de contenu Wordcraft, et les métadonnées des propriétés personnalisées du document. Elles participent donc au même historique d'annulation que le texte. Les en-têtes et les encadrés sont identifiés par une légende de tableau réservée ; les commandes ne ciblent pas un tableau ordinaire par simple position.

Le bandeau v5 conserve numéro de chapitre, matière, date et cases dans un tableau unique. Il est facultatif (`School.show_banner`, vrai par défaut pour les anciens fichiers) ; la matière Page blanche ne l'insère jamais. Le corps commence par un paragraphe normal. La migration d'un ancien bandeau déplace le titre scolaire réservé dans le bandeau, conserve les paragraphes du cours et recale le curseur sur leur identité ; elle forme une étape annulable et ne sauvegarde pas le fichier à l'insu de l'élève. Les grilles d'édition des tableaux sont masquées, leurs véritables bordures restent visibles et exportées.

La commande Normal utilise l'effacement natif des propriétés directes du paragraphe et des caractères. La gomme élargit un curseur seul au paragraphe, puis restaure sa position ; elle respecte une sélection explicite. Les deux barres occupent 98 pixels logiques, avec une rangée supplémentaire de 32 pixels pour les documents. Les outils latéraux sont fermés par défaut ; leur visibilité est une préférence locale.

Les dialogues de fichiers, imports, écritures, conversions, OCR, découverte et soumission d'impression travaillent hors du fil graphique. Les résultats portent une révision : une ouverture arrivée après une nouvelle saisie est refusée, et une sauvegarde d'une ancienne révision ne déclare pas les dernières modifications enregistrées. Les vignettes sont calculées après stabilisation de la saisie. La composition interactive du moteur reste sur le fil graphique ; son coût sur un ordinateur scolaire modeste reste à mesurer.

## Dépendances et licences

Wordcraft : MIT OU Apache-2.0, actif au tag choisi. egui/eframe : MIT OU Apache-2.0, Windows x64, hors ligne. craft-print : réutilisé depuis PDFinator pour le spooler Windows. OCR : API Windows.Media.Ocr, sans modèle Python, langue française installée requise. Tesseract (Apache-2.0) permet un paquet linguistique autonome mais augmente la distribution ; PaddleOCR (Apache-2.0) ajoute un runtime et des modèles beaucoup plus lourds. Le moteur Windows est retenu dans cette première livraison avec détection d'indisponibilité ; une autonomie linguistique totale reste à valider. Arial est lu dans Windows, jamais redistribué. Les polices libres et toutes les dépendances doivent figurer dans les notices de distribution. Pas de marques ArtCraft dans le chrome Écrinator.

## Documents simultanés (0.6)

`ui/tabs.rs` conserve une instance WordApp entière par document (32 maximum). Le document actif reste dans App ; les changements d’onglet échangent cet état avec DocumentState, sans relecture ni conversion du document. Sélection, historique, canevas, défilement, zoom, métadonnées, chemin, empreinte, statut et dialogue restent associés à leur document. Chaque instance possède ses propres canaux de réponse et fichier de récupération. Les tâches d’un onglet masqué sont surveillées et sa récupération automatique reste active.

Nouveau/Ouvrir préservent les autres documents. Ouvrir un fichier natif déjà ouvert active son onglet. Les écritures vers le fichier d’un autre onglet sont refusées. Ctrl+W demande l’enregistrement du document concerné ; quitter vérifie tous les documents successivement, et Échap annule la fermeture. Une réponse de sauvegarde reste attachée à son canal d’origine et ne peut attribuer le chemin de A au document B.

La suppression complète d’un encadré utilise une étape de l’historique de Session et remet le curseur dans un paragraphe valide. Le bandeau et les tableaux ordinaires ne sont jamais des cibles de cette commande.

## Bandeau continu v7 et outils 0.6.1

Le tableau natif reste ancré en x=0/y=0 sur toute la largeur A4 avec exclusion du corps. Le décor coloré utilise désormais surface_inset=[0,0,0,0] et un rayon de 8 points ; l’image de matière reste transparente et le décor nacré v3 est atténué à 25 %. Un paragraphe EcrBannerTitle distinct porte le titre facultatif. School::read le relit pour la sauvegarde, les onglets et Organisator. Les anciens titres de corps gardent leur priorité lors de la migration. Le chapitre reste un contrôle natif DropDown ; cases, titre et texte restent éditables.

Les dialogues de conception partagent un Modal avec actions fixes et contenu défilant. tool_fields.rs fournit les champs Formule, Tableau et Page. L’aperçu de formule utilise un document Wordcraft séparé de 420 × 100 points, rendu à 2× et mis en cache pour l’expression courante. Le document utilisateur ne change qu’après Insérer. Aucun motif généré ne remplace les champs ou le texte.

Le root et le canevas bloqués par un dialogue gardent disabled_alpha=1 ; le voile modal a un alpha de 12/255. Les contrôles derrière le dialogue restent inactifs. Le bouton + appartient au même flux défilant que les onglets.

Le chemin d’une ouverture ou d’une écriture en cours est réservé dans DocumentState.file_job dès le départ du worker. Une autre instance d’onglet ne peut ni créer un deuxième chargement du même fichier, ni écrire à cette destination avant le retour de la tâche. La réservation est relâchée à la réponse, succès ou échec. Les chemins sont normalisés avec leur parent et comparés sans distinction de casse sous Windows.

## Panoramas et géométrie fixe (0.7)

TableProps.background_crop conserve le recadrage natif du décor ; TableProps.geometry_locked vaut false par défaut. Session::run compare les propriétés, grille, rangées et propriétés de cellules des tables fixes de premier niveau avant/après une commande, et utilise le rollback existant en cas d’altération. Le texte et les contrôles des cellules ne sont pas figés. Les commandes undo/redo sont exemptées. La mise à jour volontaire du modèle via core::update_header conserve son historique habituel.

table_resize::tables_on n’expose pas les tables fixes à table_mouse/table_resize : plus de poignée, de zone de sélection de cellule ou de commande d’insertion à la souris. Les tableaux ordinaires gardent leur comportement.

subjects::background_crop calcule un recadrage cover proportionnel au format 595.276 × 136 points. Les originaux restent intacts ; build.rs encode des dérivés JPEG. Le document natif embarque uniquement son fond de matière, pas les 13. Le panneau d’aperçu du dialogue utilise le même recadrage. school_interchange_copy ajoute une illustration explicite aux copies ODT/DOCX, sans toucher au document source. Le PDF ne passe pas par ce fallback.

Le champ optionnel background_wash ajoute un éclaircissement blanc progressif derrière les informations : 16 bandes vectorielles de transition puis un voile à 88 %. Le décor de gauche reste intact. Ce rendu est partagé par le canevas, le PDF et l’impression ; le contrôle indépendant mesure aussi la clarté de la zone de lecture.


## Évolution 0.8.0

Les nouveaux enregistrements utilisent ODT, avec une partie privée Ecrinator/document.json contenant l’enveloppe native versionnée. odt_project.rs compare les CRC/tailles des parties publiques : une modification externe invalide l’ancien état natif et laisse la priorité au contenu ODF. Ce contrôle détecte des changements et ne constitue pas une authentification. Le paquet est écrit neuf en une seule archive finale ; new_append a été écarté après un échec d’ouverture dans LibreOffice 26.2.6.2, reproduit puis corrigé.

odt_design.rs enrichit uniquement notre copie exportée avec un fond de tableau ODF 1.3 et des styles de cellules pour les encadrés. Référence : https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part3-schema.html (§17.3, §17.15, §17.18). Les textes et tableaux restent éditables dans Writer. Les figures/frises/graphiques ont un PNG de remplacement haute résolution ; les formules gardent MathML. Le modèle natif reste modifiable dans Écrinator à la réouverture de son ODT inchangé. Pagination et polices peuvent différer dans un autre logiciel.

timeline.rs conserve un modèle versionné dans Graphic.app_data et produit des formes/textes vectoriels pour l’éditeur et le PDF. La frise assume un espacement régulier, explicitement indiqué. library.rs lit le catalogue JSON embarqué et des images incluses à la compilation ; aucune requête réseau ne part de l’application. Les téléchargements, auteurs, licences et empreintes sont documentés par fichier. L’image insérée et son crédit forment une seule opération annulable.

Le titre de matière reste du texte Noto Serif gras italique, pour conserver sélection et accessibilité. Le bandeau occupe 100 points. Les contrôles ecr.work-kind constituent un groupe exclusif ; School conserve les trois booléens historiques pour relire les anciens fichiers et les normalise avant sauvegarde.


## Bibliothèque et provenance 0.9

`library.rs` lit le catalogue compilé et les PNG/miniatures intégrés par `build.rs`. Aucun fichier compagnon n’est requis. Aucun appel réseau à l’exécution. Les tailles sont bornées et les empreintes vérifiées. Le pack est fabriqué par `scripts/package_library.py` ; la provenance historique reste dans les licences et sources distribuées. `image_credits.rs` porte les attributions indépendamment des pages. Les propriétés natives et ODF conservent ces données après réouverture. Le menu contextuel est injecté dans `Services` ; les champs de provenance restent hors du moteur de document.

`integrations.rs::write_relocated` effectue le transfert vérifié ; les reçus asynchrones restent attachés à leur onglet. `last_routing` est indépendant de la copie d’affichage des métadonnées. Un changement de type rend immédiatement la sauvegarde de récupération exigible, puis le classement suit.


## Bibliothèque intégrée 0.11
6 086 entrées : catalogue validé à la construction, images et miniatures incluses dans les données statiques de l’exécutable. Chaque lecture contrôle son SHA-256. Les miniatures restent chargées à la demande (96 en cache, 24 par page). Le texte normalisé de recherche est calculé une seule fois par entrée. Le pack généré par package_library.py sert seulement à l’archive facultative des sources/attributions. Les installeurs et portables ne distribuent plus library.eclib.
check_organizer valide les associations sans créer de dossier. Une association périmée est mise en pause dans les préférences ; la récupération des documents continue. Le choix d’un espace valide le normalise à sa racine et active le rangement.
