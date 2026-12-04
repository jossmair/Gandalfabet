//! Short, editable school scaffolds. Prompts help the pupil; no generated answers.
use std::sync::Arc;
use wordcraft_doc::{Block, Pos, Table, para_block, props::Rgb};
use wordcraft_engine::{Selection, Session};
pub struct Tool {
    pub id: &'static str,
    pub subjects: &'static [&'static str],
    pub title: &'static str,
    pub icon: &'static str,
    pub help: &'static str,
    pub fields: &'static [(&'static str, &'static str)],
    pub columns: &'static [&'static str],
}
macro_rules! tool{($id:literal,[$($s:literal),*],$title:literal,$icon:literal,$help:literal,[$(($label:literal,$hint:literal)),*],[$($col:literal),*])=>{Tool{id:$id,subjects:&[$($s),*],title:$title,icon:$icon,help:$help,fields:&[$(($label,$hint)),*],columns:&[$($col),*]}};}
pub const TOOLS: &[Tool] = &[
    tool!("debat-emc",["EMC"],"Débat argumenté","quote","Construis ton avis et écoute les autres.",[("Question du débat","De quoi discutons-nous ?"),("Mon avis","Je pense que…"),("Argument et exemple","Pourquoi ? Avec quel exemple ?"),("Un autre point de vue","Que répondent les autres ?"),("Conclusion","Mon avis a-t-il changé ?")],[]),
    tool!("droits-emc",["EMC"],"Droits et devoirs","source","Analyse une situation de citoyenneté.",[("Situation","Qui ? Où ? Que se passe-t-il ?"),("Droit concerné","Quel droit faut-il respecter ?"),("Devoir ou règle","Quelle règle s’applique ?"),("Solution proposée","Comment agir et pourquoi ?")],[]),
    tool!("verbes-anglais",["Anglais"],"Verbes irréguliers essentiels","table","18 verbes courants, modifiables dans le cours.",[],["Base verbale","Prétérit","Participe passé","Sens"]),
    tool!("dialogue-langues",["Anglais","Espagnol","Allemand"],"Préparer un dialogue","quote","Prépare une conversation dans la langue du cours.",[("Situation et rôles","Qui parle ? Où ?"),("Expressions utiles","Saluer, demander, répondre…"),("Mon dialogue","Écris les répliques."),("À vérifier","Vocabulaire, conjugaison et ponctuation.")],[]),
    tool!("conjugaison-langues",["Anglais","Espagnol","Allemand"],"Conjuguer dans la langue du cours","table","Choisis le verbe et le temps.",[("Verbe et temps","")],["Pronom","Forme du verbe"]),
    tool!("besoin-techno",["Technologie"],"Cahier des charges","source","Décris un objet et les besoins auxquels il répond.",[("Objet technique","Quel objet étudions-nous ?"),("Utilisateur et besoin","Pour qui ? Pour quoi faire ?"),("Fonctions","Que doit faire l’objet ?"),("Contraintes","Sécurité, coût, matériaux, environnement…"),("Vérification","Comment tester si le besoin est satisfait ?")],[]),
    tool!(
        "recit",
        ["Français"],
        "Préparer un récit",
        "chapter",
        "Organise tes idées avant de rédiger.",
        [
            ("Personnages", "Qui ?"),
            ("Lieu et époque", "Où et quand ?"),
            ("Problème", "Que se passe-t-il ?"),
            ("Actions et fin", "Comment l’histoire se termine-t-elle ?")
        ],
        []
    ),
    tool!(
        "lecture",
        ["Français"],
        "Comprendre un texte",
        "book",
        "Repère les informations et justifie avec le texte.",
        [
            ("De quoi parle le texte ?", "Une ou deux phrases."),
            ("Ce que je comprends", "Mes idées et mes indices."),
            (
                "Une citation utile",
                "Je recopie un passage et je l’explique."
            )
        ],
        []
    ),
    tool!(
        "conjugaison",
        ["Français"],
        "Tableau de conjugaison",
        "table",
        "Complète avec le verbe et le temps étudiés.",
        [("Verbe et temps", "")],
        ["Personne", "Forme du verbe"]
    ),
    tool!(
        "probleme",
        ["Mathématiques"],
        "Résoudre un problème",
        "method",
        "Avance étape par étape, puis vérifie.",
        [
            ("Je cherche", "La question, avec l’unité attendue."),
            ("Je connais", "Les données utiles."),
            ("Je calcule", "Mon raisonnement et mes calculs."),
            ("Je réponds et je vérifie", "Une phrase avec l’unité.")
        ],
        []
    ),
    tool!(
        "proportion",
        ["Mathématiques"],
        "Proportionnalité",
        "table",
        "Un tableau prêt à compléter ; indique les grandeurs et leurs unités.",
        [],
        ["Grandeur / unité", "Valeur 1", "Valeur 2", "Valeur 3"]
    ),
    tool!(
        "geometrie",
        ["Mathématiques"],
        "Justifier en géométrie",
        "figure",
        "Distingue ce que tu sais, la propriété et la conclusion.",
        [
            ("Données et figure", "Ce que je sais."),
            ("Propriété utilisée", "La règle qui permet de conclure."),
            ("Conclusion", "Ce que j’ai démontré.")
        ],
        []
    ),
    tool!(
        "document",
        ["Histoire-géographie", "Français", "EMC"],
        "Présenter un document",
        "source",
        "Une aide pour identifier, comprendre et expliquer un document.",
        [
            (
                "Nature, auteur et date",
                "Qui a produit ce document ? Quand ?"
            ),
            ("Sujet et contexte", "De quoi parle-t-il ?"),
            ("Informations importantes", "Les éléments que je relève."),
            ("Ce qu’il nous apprend", "Mon explication.")
        ],
        []
    ),
    tool!(
        "croquis",
        ["Histoire-géographie"],
        "Légende d’un croquis",
        "map",
        "Choisis des figurés simples et classe ta légende.",
        [("Titre du croquis", "")],
        ["Figuré", "Ce qu’il représente", "Partie de la légende"]
    ),
    tool!(
        "reperes",
        ["Histoire-géographie"],
        "Mes repères d’histoire",
        "timeline",
        "Retiens une date, un événement et sa signification.",
        [],
        ["Date / période", "Événement", "Pourquoi c’est important"]
    ),
    tool!(
        "argumenter",
        ["EMC", "Français"],
        "Donner un avis argumenté",
        "quote",
        "Une idée, une raison, un exemple ; écoute aussi les autres avis.",
        [
            ("Mon avis", ""),
            ("Mon argument", "Pourquoi ?"),
            ("Mon exemple", "Un fait ou une situation."),
            ("Un autre point de vue", "Je réponds avec respect.")
        ],
        []
    ),
    tool!(
        "regle",
        ["EMC"],
        "Comprendre une règle",
        "definition",
        "Relie une règle à une situation concrète.",
        [
            ("La règle ou le droit", ""),
            ("À quoi sert-il ?", ""),
            ("Une situation concrète", ""),
            ("Comment agir ?", "")
        ],
        []
    ),
    tool!(
        "lexique",
        ["Anglais", "Espagnol", "Allemand"],
        "Mon lexique bilingue",
        "vocabulary",
        "Ajoute un mot, sa traduction et un exemple personnel.",
        [],
        ["Mot / expression", "Traduction", "Mon exemple"]
    ),
    tool!(
        "dialogue",
        ["Anglais", "Espagnol", "Allemand", "Français"],
        "Préparer un dialogue",
        "edu-dialogue",
        "Définis la situation, puis répartis les répliques.",
        [("Situation et personnages", "")],
        ["Qui parle ?", "Réplique", "Intention / prononciation"]
    ),
    tool!(
        "comprehension",
        ["Anglais", "Espagnol", "Allemand"],
        "Comprendre un document",
        "headphones",
        "Repère l’essentiel avant les détails.",
        [
            ("Qui ? Où ? Quand ?", ""),
            ("Le sujet principal", ""),
            ("Les mots ou indices utiles", ""),
            ("Ce que je peux résumer", "")
        ],
        []
    ),
    tool!(
        "demarche",
        ["SVT", "Physique-chimie"],
        "Démarche scientifique",
        "hypothesis",
        "Une question, une hypothèse, une vérification, une conclusion.",
        [
            ("Question", "Quel problème est-ce que je cherche à résoudre ?"),
            ("Hypothèse", "Ce que je pense et ce que je prévois."),
            ("Expérience / observations", "Comment vérifier ?"),
            ("Résultats", "Je note mes observations et mes mesures."),
            (
                "Conclusion",
                "Mon hypothèse est-elle confirmée par les résultats ?"
            )
        ],
        []
    ),
    tool!(
        "observer",
        ["SVT"],
        "Faire un dessin d’observation",
        "diagram",
        "Prépare ton dessin sans confondre observation et interprétation.",
        [
            (
                "Titre de l’observation",
                "Objet observé, outil utilisé, grossissement si connu."
            ),
            ("Mon dessin", "Insère un schéma à légender ou dessine-le."),
            (
                "Légende",
                "Traits droits, noms lisibles, sans croiser les traits."
            ),
            ("Ce que j’observe", "Je décris les faits.")
        ],
        []
    ),
    tool!(
        "comparer",
        ["SVT", "Arts plastiques", "Éducation musicale"],
        "Comparer deux éléments",
        "table",
        "Choisis des critères et relève les ressemblances et différences.",
        [],
        ["Critère", "Élément A", "Élément B"]
    ),
    tool!(
        "protocole",
        ["Physique-chimie", "SVT"],
        "Préparer une expérience",
        "hypothesis",
        "Prévois le matériel, les étapes et les règles de sécurité indiquées par ton professeur.",
        [
            ("But de l’expérience", ""),
            ("Matériel", ""),
            ("Précautions", ""),
            ("Étapes numérotées", ""),
            ("Ce que je mesure ou observe", "")
        ],
        []
    ),
    tool!(
        "mesures",
        ["Physique-chimie", "Technologie"],
        "Tableau de mesures",
        "results",
        "Écris les unités dans les en-têtes avant de relever les mesures.",
        [],
        [
            "Essai / temps",
            "Grandeur 1 (unité)",
            "Grandeur 2 (unité)",
            "Observation"
        ]
    ),
    tool!(
        "charges",
        ["Technologie"],
        "Cahier des charges",
        "method",
        "Décris le besoin avant de choisir une solution.",
        [
            ("À qui l’objet rend-il service ?", ""),
            ("Sur quoi agit-il ?", ""),
            ("Dans quel but ?", "")
        ],
        ["Contrainte", "Critère", "Valeur attendue"]
    ),
    tool!(
        "fonctions",
        ["Technologie"],
        "Fonctions et solutions",
        "property",
        "Distingue le besoin, la fonction technique et la solution.",
        [],
        ["Fonction technique", "Solution choisie", "Pourquoi ?"]
    ),
    tool!(
        "algorithme",
        ["Technologie", "Mathématiques"],
        "Décrire un algorithme",
        "method",
        "Explique les étapes avec des phrases courtes.",
        [
            ("Données de départ", ""),
            ("Étapes / conditions", "Si… alors… sinon… Répéter…"),
            ("Résultat attendu", ""),
            ("Je teste avec un exemple", "")
        ],
        []
    ),
    tool!(
        "oeuvre",
        ["Arts plastiques"],
        "Observer une œuvre",
        "observation",
        "Décris d’abord ce que tu vois, puis explique tes choix.",
        [
            ("Titre, auteur, date, technique", ""),
            ("Ce que je vois", "Formes, couleurs, composition, matière."),
            (
                "Ce que cela produit",
                "Effets et impressions, avec des indices."
            ),
            ("Mon interprétation", "")
        ],
        []
    ),
    tool!(
        "projet",
        ["Arts plastiques"],
        "Préparer une création",
        "palette",
        "Organise ton projet sans chercher une réponse unique.",
        [
            ("Consigne et intention", ""),
            ("Croquis / recherches", ""),
            ("Matériaux et étapes", ""),
            ("Ce que je garde ou j’améliore", "")
        ],
        []
    ),
    tool!(
        "ecoute",
        ["Éducation musicale"],
        "Fiche d’écoute",
        "headphones",
        "Écoute plusieurs fois et justifie avec ce que tu entends.",
        [
            ("Œuvre, auteur, interprète", ""),
            ("Voix et instruments", ""),
            ("Tempo, nuances, caractère", ""),
            ("Structure et changements", ""),
            ("Mon ressenti et ses indices", "")
        ],
        []
    ),
    tool!(
        "rythme",
        ["Éducation musicale"],
        "Préparer un rythme",
        "music",
        "Insère une portée ou une grille vierge depuis la bibliothèque.",
        [
            ("Mesure et pulsation", ""),
            ("Mon rythme", ""),
            (
                "Comment le réaliser ?",
                "Frapper, parler ou jouer avec les consignes du professeur."
            )
        ],
        []
    ),
    tool!(
        "notes",
        ["Autre matière", "Page blanche"],
        "Organiser mes notes",
        "chapter",
        "Une structure courte pour retrouver l’essentiel.",
        [
            ("Idée principale", ""),
            ("Informations utiles", ""),
            ("Exemple", ""),
            ("À retenir", "")
        ],
        []
    ),
];
pub fn for_subject(subject: &str) -> impl Iterator<Item = &'static Tool> + '_ {
    TOOLS.iter().filter(move |t| t.subjects.contains(&subject))
}
pub fn get(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.id == id)
}
#[derive(Clone, Debug)]
pub struct Sheet {
    pub title: String,
    pub fields: Vec<(String, String)>,
    pub columns: Vec<String>,
    pub rows: usize,
}
impl Sheet {
    pub fn from_tool(t: &Tool) -> Self {
        Self {
            title: t.title.into(),
            fields: t
                .fields
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            columns: t.columns.iter().map(|s| s.to_string()).collect(),
            rows: if t.id=="verbes-anglais"{19}else if matches!(t.id,"conjugaison"|"conjugaison-langues") {
                7
            } else if t.id == "proportion" {
                2
            } else {
                5
            },
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty()
            || self.title.chars().count() > 100
            || self.fields.len() > 12
            || self.columns.len() > 8
            || self.rows < 2
            || self.rows > 20
            || self.fields.iter().any(|(a, b)| {
                a.trim().is_empty() || a.chars().count() > 120 || b.chars().count() > 250
            })
            || self
                .columns
                .iter()
                .any(|c| c.trim().is_empty() || c.chars().count() > 50)
            || (self.fields.is_empty() && self.columns.is_empty())
        {
            Err("Ajoute une étape ou un tableau et complète les titres.".into())
        } else {
            Ok(())
        }
    }
}
pub fn insert(s: &mut Session, id: &str) -> Result<(), String> {
    let tool = get(id).ok_or("Modèle inconnu")?;
    insert_sheet(s, id, &Sheet::from_tool(tool))
}
pub fn insert_sheet(s: &mut Session, id: &str, sheet: &Sheet) -> Result<(), String> {
    sheet.validate()?;
    crate::core::ensure_writing_selection(s)?;
    let snapshot = s.edit_snapshot();
    s.checkpoint("Insérer une fiche d’aide");
    let result = (|| {
        let focus = s.sel.focus.clone();
        let at = if focus.path.0.len() == 1 {
            s.doc.split_paragraph(&focus).map_err(|e| e.to_string())?
        } else {
            let i = focus.path.0.first().copied().ok_or("Position absente")? as usize + 1;
            if i >= s.doc.body.len() {
                s.doc.body.push(para_block(wordcraft_doc::Paragraph::new()));
            }
            Pos::body(i, 0)
        };
        let mut blocks = vec![para_block(crate::core::text(
            &sheet.title,
            15.,
            true,
            Rgb(25, 57, 97),
        ))];
        if let Some(b)=blocks.first_mut(){if let Block::Para(p)=std::sync::Arc::make_mut(b){p.props.style=Some(crate::content_metrics::SCAFFOLD.into());}}
        let width = s
            .doc
            .sections()
            .first()
            .map(|(_, p)| p.text_width())
            .unwrap_or(460.);
        s.doc.media.insert(
            crate::pedagogy::icon_key("Méthode"),
            Arc::new(crate::pedagogy::icon_png("Méthode").to_vec()),
        );
        for (i, (label, hint)) in sheet.fields.iter().enumerate() {
            let mut heading = crate::core::text(
                &format!("{}. {}", i + 1, label),
                12.,
                true,
                Rgb(34, 79, 139),
            );
            heading.props.style=Some(crate::content_metrics::SCAFFOLD.into());
            heading.props.space_before = Some(9.);
            heading.props.space_after = Some(4.);
            blocks.push(para_block(heading));
            let mut answer=if hint.trim().is_empty(){crate::core::text("",12.,false,Rgb(30,49,73))}else{crate::content_metrics::guided_paragraph(hint)?};
            answer.props.space_after = Some(14.);
            blocks.push(para_block(answer));
        }
        if !sheet.columns.is_empty() {
            let mut t = Table::new(sheet.rows, sheet.columns.len(), (width - 40.).max(60.));
            for (i, title) in sheet.columns.iter().enumerate() {
                if let Some(cell) = t.rows.first_mut().and_then(|r| r.cells.get_mut(i)) {
                    cell.blocks = vec![para_block(crate::core::text(
                        title,
                        11.,
                        true,
                        Rgb(25, 57, 97),
                    ))];
                    cell.props.shading = Some(Rgb(237, 243, 250));
                }
            }
            if matches!(id,"conjugaison"|"conjugaison-langues") && sheet.columns.len()>=2{
                let labels=if id=="conjugaison"{["Je","Tu","Il / elle / on","Nous","Vous","Ils / elles"]}else{match crate::core::School::read(&s.doc).subject.as_str(){"Anglais"=>["I","You","He / she / it","We","You","They"],"Allemand"=>["ich","du","er / sie / es","wir","ihr","sie / Sie"],_=>["yo","tú","él / ella / usted","nosotros / nosotras","vosotros / vosotras","ellos / ellas / ustedes"]}};
                for(row,label)in t.rows.iter_mut().skip(1).zip(labels){row.cells[0].blocks=vec![para_block(crate::core::text(label,11.,false,Rgb(25,57,97)))];}
            }
            if id=="verbes-anglais"&&sheet.columns.len()==4{for(row,values)in t.rows.iter_mut().skip(1).zip(IRREGULAR){for(cell,text)in row.cells.iter_mut().zip(values){cell.blocks=vec![para_block(crate::core::text(text,11.,false,Rgb(25,57,97)))];}}}
            t.props.borders=Some(wordcraft_doc::props::Borders::all(wordcraft_doc::props::Border{color:Some(Rgb(180,200,225)),..wordcraft_doc::props::Border::single(0.6)}));
            for row in &mut t.rows{for cell in &mut row.cells{cell.props.borders=t.props.borders.clone();}}
            blocks.push(Arc::new(Block::Table(t)));
        }
        let mut sheet_table = Table::new(1, 1, width);
        sheet_table.props.style=None;
        sheet_table.props.caption = Some(format!("Écrinator · fiche {id}"));
        sheet_table.props.description = Some("Écrinator.Fiche.v1".into());
        sheet_table.props.corner_radius = Some(11.);
        sheet_table.props.cell_margins = Some([14., 18., 14., 18.]);
        sheet_table.props.shading = Some(Rgb(244,248,255));
        sheet_table.rows[0].cells[0].props.shading=Some(Rgb(244,248,255));
        sheet_table.props.borders = Some(wordcraft_doc::props::Borders::box_(
            wordcraft_doc::props::Border {
                color: Some(Rgb(203, 218, 239)),
                ..wordcraft_doc::props::Border::single(0.7)
            },
        ));
        if let Some(borders)=&mut sheet_table.props.borders{if let Some(left)=&mut borders.left {left.width=2.;left.color=Some(Rgb(67,115,190));}}
        sheet_table.rows[0].cells[0].blocks = blocks;
        let blocks = vec![Arc::new(Block::Table(sheet_table))];
        let index = at.path.last();
        let count = blocks.len();
        let container = s
            .doc
            .container_mut(at.story, &at.path)
            .map_err(|e| e.to_string())?;
        container.splice(index..index, blocks);
        s.sel = Selection::caret(Pos {
            path: at.path.with_last(index + count),
            off: 0,
            ..at
        });
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(snapshot);
    }
    result
}
pub struct Units {
    pub family: usize,
    pub value: String,
    pub from: usize,
    pub to: usize,
}
impl Default for Units {
    fn default() -> Self {
        Self {
            family: 0,
            value: "10".into(),
            from: 2,
            to: 0,
        }
    }
}
pub const FAMILIES: &[&str] = &["Longueur", "Masse", "Durée", "Capacité", "Aire", "Volume"];
pub fn units(family: usize) -> &'static [(&'static str, f64)] {
    match family {
        0 => &[("m", 1.), ("km", 1000.), ("cm", 0.01), ("mm", 0.001)],
        1 => &[("kg", 1.), ("g", 0.001), ("mg", 0.000001), ("t", 1000.)],
        2 => &[("s", 1.), ("min", 60.), ("h", 3600.)],
        3 => &[("L", 1.), ("mL", 0.001), ("cL", 0.01)],
        4 => &[("m²", 1.), ("cm²", 0.0001), ("mm²", 0.000001)],
        _ => &[("m³", 1.), ("dm³", 0.001), ("cm³", 0.000001)],
    }
}
impl Units {
    pub fn result(&self) -> Result<String, String> {
        let value = self
            .value
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| "Écris un nombre, par exemple 2,5.")?;
        if !value.is_finite() || value.abs() > 1e12 {
            return Err("Ce nombre est trop grand.".into());
        }
        let all = units(self.family);
        let from = all.get(self.from).ok_or("Choisis l’unité de départ")?;
        let to = all.get(self.to).ok_or("Choisis l’unité d’arrivée")?;
        let answer = value * from.1 / to.1;
        let answer_text = if answer != 0. && answer.abs() < 1e-8 {
            answer.to_string()
        } else {
            format!("{answer:.9}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        }
        .replace('.', ",");
        Ok(format!(
            "{} {} = {} {}",
            self.value.trim(),
            from.0,
            answer_text,
            to.0
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_subject_has_actionable_helpers() {
        for subject in crate::core::SUBJECTS {
            assert!(for_subject(subject).next().is_some(), "{subject}");
        }
    }
    #[test]
    fn conversions_handle_french_decimals_and_squared_units() {
        let mut u = Units::default();
        u.value = "2,5".into();
        assert_eq!(u.result().unwrap(), "2,5 cm = 0,025 m");
        u.family = 4;
        u.value = "10000".into();
        u.from = 1;
        u.to = 0;
        assert_eq!(u.result().unwrap(), "10000 cm² = 1 m²");
        u.value = "NaN".into();
        assert!(u.result().is_err());
    }
    #[test]
    fn helpers_preserve_text_undo_and_odt() {
        let mut s = Session::new(crate::core::new_document(&Default::default()).unwrap());
        s.sel = Selection::caret(crate::core::writing_position(&s.doc));
        s.run("text.insert", &serde_json::json!({"text":"Mon cours"}))
            .unwrap();
        let before = s.doc.clone();
        insert(&mut s, "demarche").unwrap();
        assert!(
            s.doc
                .plain_text(wordcraft_doc::StoryRef::Body)
                .contains("Mon cours")
        );
        let bytes = crate::odt_project::encode(&s.doc).unwrap();
        assert_eq!(crate::odt_project::open("test.odt", &bytes).unwrap(), s.doc);
        s.undo();
        assert_eq!(s.doc, before);
    }
}

/// Repair only generated worksheets whose nested grid exceeds their padded cell.
pub fn repair_widths(doc:&mut wordcraft_doc::Document){
 for block in &mut doc.body{let wordcraft_doc::Block::Table(t)=std::sync::Arc::make_mut(block)else{continue;};
  if !t.props.caption.as_deref().is_some_and(|c|c.starts_with("Écrinator · fiche ")){continue;}
  let available=(t.grid.iter().sum::<f32>()-40.).max(60.);
  for row in &mut t.rows{for cell in &mut row.cells{for block in &mut cell.blocks{if let wordcraft_doc::Block::Table(inner)=std::sync::Arc::make_mut(block){let old=inner.grid.iter().sum::<f32>();if old>available{let ratio=available/old;for w in &mut inner.grid{*w*=ratio;}if let Some(w)=&mut inner.props.width{*w=(*w).min(available);}for row in &mut inner.rows{for cell in &mut row.cells{if let Some(w)=&mut cell.props.width{*w*=ratio;}}}}}}}}
 }
}

/// Common forms, deliberately a finite introductory list, not an exhaustive dictionary.
pub const IRREGULAR:[[&str;4];18]=[
["be","was / were","been","être"],["have","had","had","avoir"],["do","did","done","faire"],["go","went","gone","aller"],["come","came","come","venir"],["see","saw","seen","voir"],["take","took","taken","prendre"],["give","gave","given","donner"],["make","made","made","fabriquer / faire"],["know","knew","known","savoir / connaître"],["think","thought","thought","penser"],["say","said","said","dire"],["write","wrote","written","écrire"],["read","read","read","lire"],["eat","ate","eaten","manger"],["drink","drank","drunk","boire"],["buy","bought","bought","acheter"],["find","found","found","trouver"]];
