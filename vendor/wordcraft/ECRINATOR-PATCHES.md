## 0.30.0 — sélection de tracés par le client

`CanvasState.hide_native_object_frame` (false par défaut) permet au client de dessiner des poignées adaptées sans afficher aussi le rectangle natif. Aucun changement de sélection ni de document. Le rognage conserve ses propres poignées. Écrinator active cette option seulement sur ses dessins ouverts ; tests souris des extrémités, annulation et captures natives.

# Local Écrinator extension — 2026-10-23

Base: Wordcraft v0.9.0, commit `2e6db0bd88795e80375176c01665cff7dbe2b057`.
This checkout now carries a small local extension; it is not an unmodified upstream release.

- `crates/doc/src/props.rs`: optional `TableProps.corner_radius`, points, native serialization with old-file defaults. No change to cell content or editing semantics.
- `crates/layout/src/rounded_tables.rs`, `display.rs`, `lib.rs`: uniform single-row tables may draw a rounded surface and an accent. Cell bounds and text layout stay intact. Each page fragment receives its own decoration through the existing shared display list, also used by PDF, printing and thumbnails.
- `crates/pdf/src/lib.rs`: provide rounded cell bounds when drawing one tagged item at a time; only the first cell paints the shared background. Independent pypdf content-stream checks assert cubic corner paths in the exported PDF, alongside selectable card text.
- Ordinary tables, tables with varied cell backgrounds, multi-row tables and invalid radii retain the normal renderer. No screenshot or text-as-image substitute.
- DOCX and ODT retain editable tables, text, icons, colours and straight corners; this native extension is not written as a nonstandard OOXML/ODF border property.

Focused coverage lives in Écrinator `tests/pedagogy_design.rs`: editable native round trip with icons, shared draw list, continuation over pages, invalid radius fallback, undoable legacy migration and spacing between cards. Root tests and packaged checks are described in Écrinator `docs/VALIDATION.md`. No claim is made that the complete upstream CI or WASM gate was run for this local distribution.

All upstream licences and notices remain intact. The assets are original Ergonatus resources outside this vendor tree. The shared internal `craftrules` checkout is absent in this environment; the available Wordcraft `AGENTS.md` and its published local architecture/roadmap were read.

- 0.6: optional TableProps.background_media and background_alpha for a decorative image below editable cell content. Invalid opacity uses the default; finite values are clamped to [0,1]. The shared draw list emits an image with explicit alpha. Normal upstream TableFloat anchors the school header at the first page’s top edge; the existing layout supplies text exclusion, without changing page margins. The application adapts the export copy to an inline, printable-width ODT table because the ODT writer does not preserve that float or its decorative background. DOCX keeps native table positioning and editable content but does not serialize this decorative image property. Root banner tests check bounds, body exclusion, next-page margins, independent subject colours and ODT width.

- Latest 0.6 refinement: optional TableProps.surface_inset creates real empty areas around a rounded card surface without changing cell bounds. The school banner leaves its subject illustration on transparent paper. Its alpha PNG was created outside this vendor tree by ImageGen. `layout/school_controls.rs` draws the isolated symbols of tagged school checkbox paragraphs as vector rounded boxes/ticks; text and native ContentControl stay editable. `display.rs` applies this only to `ecr.*` checkbox paragraphs. `ui-egui/src/content_controls.rs` keeps the chapter list affordance visible and gives school check labels a click target. A chapter remains a native DropDown and uses developer.chooseItem, retaining undo and serialization. Root tests exercise the actual arrow and label click and assert the shared vector draws. Other control tags keep upstream appearance.


## 24 octobre 2026 — fonds de matière et géométrie fixe

TableProps ajoute background_crop (recadrage non destructif) et geometry_locked (false par défaut, sérialisation native uniquement). rounded_tables transmet le recadrage à Draw::Image, partagé par éditeur, raster et PDF. Les cibles de table_resize excluent les tables fixes : ni poignées ni déplacement/insertions de souris. Session::run restaure l’état si une commande ordinaire supprime ou altère la géométrie d’une table de modèle fixe de premier niveau ; texte et contrôles restent éditables, annulation/rétablissement restent autorisés. Le verrou ne constitue pas une sécurité de document, il protège une composition d’interface. La CI amont complète n’a pas été exécutée ; tests natifs Écrinator, rendu et distributions sont consignés dans docs/VALIDATION.md à la racine.

Le champ optionnel background_wash ajoute un éclaircissement blanc progressif derrière les informations : 16 bandes vectorielles de transition puis un voile à 88 %. Le décor de gauche reste intact. Ce rendu est partagé par le canevas, le PDF et l’impression ; le contrôle indépendant mesure aussi la clarté de la zone de lecture.


## Version 0.8.0

ContentControl.exclusive_group est optionnel (vide pour les anciens documents). developer.toggleCheckBox met à jour les pairs d’un même groupe dans la même story, vérifie d’abord les verrous puis effectue l’opération en une seule étape annulable. Un groupe ne peut pas rester sans choix ; les cases ordinaires gardent leur comportement amont. Les contrôles scolaires sont testés avec annulation/rétablissement, persistance et classement réel dans Organisator.

Graphic.app_data est une chaîne optionnelle native, absente par défaut. Écrinator y place uniquement son modèle JSON de frise versionné ; les objets Chart/SmartArt amont l’initialisent à None. Les lecteurs DOCX gardent leur comportement. Le remplacement PNG d’une frise en DOCX/ODT est réalisé par les exporteurs à la racine, sans changer le modèle de travail.

Le fond panoramique est maintenant conservé dans la copie ODT par une propriété standard style:background-image, ajoutée à la racine dans odt_design.rs. Les arrondis de tableaux restent propres au natif/PDF. Les contrôles et la géométrie spécifiques restent dans l’état privé de l’ODT, pas dans ses structures publiques ODF.


## Version 0.9.0 — protection et menu de provenance

TableProps.content_locked est false par défaut et optionnel dans la sérialisation native. Session::run restaure toute modification du contenu d’une table protégée, sauf developer.chooseItem, developer.toggleCheckBox et l’historique d’annulation/rétablissement. La souris ne place pas le curseur dans ce modèle ; les contrôles natifs restent actifs. La sélection Ctrl+A limitée au cours est propre à l’application racine.

Services.context_menu_extra est une fonction facultative de lecture (Session, egui::Ui), appelée avant les actions ordinaires du menu contextuel. Aucun crédit, réseau ou règle de licence n’est codé dans le moteur ; Écrinator lit ses propres métadonnées dans cette fonction. L’ODT public et le PDF conservent les attributions via les exporteurs racine.

## Version 0.23.0 — présentation DYS distincte

Session conserve une copie de présentation facultative, liée à la révision et à l’identité du document. set_presentation vérifie le texte et la topologie des paragraphes du corps ; touch invalide cette copie. Le layout et le canevas lisent display_doc ; les commandes, le presse-papiers, l’historique et le stockage continuent à lire doc. Les chemins et offsets restent identiques. Les métadonnées applicatives et la construction des aides restent à la racine, sans dépendance linguistique dans Wordcraft. La copie de présentation est exclue des snapshots d’édition. Les contrôles natifs et exports Écrinator sont testés localement ; la CI amont et WASM ne sont pas annoncés comme exécutés.

Le lecteur ODT ne retient une représentation draw:image que si make_img sait la décoder. Un SVG non pris en charge peut ainsi être suivi du PNG de secours du même cadre, au lieu de faire disparaître l’objet. Les exports SVG et leur attribution restent gérés par l’application.

## Version 0.24.0 — choix de type identifiables à la souris

Les contrôles natifs du groupe exclusif ecr.work-kind reçoivent une présentation d’écran avec rond, fond actif et contour de survol, sans changer leur texte ni leur commande developer.toggleCheckBox. Les zones de clic sont bornées à la composition scolaire. Le curseur main des contrôles est posé après les curseurs ordinaires du canevas pour rester visible. Le modèle, l’annulation, les raccourcis et les exports restent ceux des contrôles amont. Tests natifs d’interaction exécutés dans Écrinator ; aucune CI complète amont ou WASM annoncée.
