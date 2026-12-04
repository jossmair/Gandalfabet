//! Editable school tables. Operations are annotations, never automatic answers.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wordcraft_doc::{
    Block, InlineObject, Paragraph, Path, Pos, Table,
    graphic::{Graphic, GraphicItem, GraphicKind, PathSeg, TextAlign},
    para::{Float, ShapeKind},
    para_block,
    props::{Align, Border, Borders, HeightRule, Rgb, VAlign},
};
use wordcraft_engine::{Selection, Session};

const PREFIX: &str = "ecrinator-math-table-v1:";
const INK: Rgb = Rgb(30, 49, 73);
const BLUE: Rgb = Rgb(40, 99, 206);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ColumnLink {
    Operation {
        from: usize,
        to: usize,
        label: String,
    },
    Sum {
        first: usize,
        second: usize,
        to: usize,
    },
    Difference { first:usize, second:usize, to:usize },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proportion {
    #[serde(default)] pub column_weights:Vec<f32>,
    #[serde(default)] pub link_colors:Vec<[u8;3]>,
    #[serde(default)] pub row_color:Option<[u8;3]>,
    pub values: Vec<Vec<String>>,
    pub links: Vec<ColumnLink>,
    /// Normalised manual positions; absent entries keep the automatic layout.
    #[serde(default)]
    pub bubble_positions: Vec<Option<[f32; 2]>>,
    pub row_operation: String,
    #[serde(default)]
    pub row_bubble_position: Option<[f32; 2]>,
    #[serde(default)]
    pub row_reverse: bool,
    pub width: f32,
    pub row_height: f32,
    pub font_size: f32,
}
impl Default for Proportion {
    fn default() -> Self {
        Self {
            column_weights:vec![],link_colors:vec![],row_color:None,
            values: vec![vec![String::new(); 4]; 2],
            links: vec![],
            bubble_positions: vec![],
            row_operation: String::new(),
            row_bubble_position: None,
            row_reverse: false,
            width: 450.,
            row_height: 36.,
            font_size: 14.,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitGroup {
    pub label: String,
    pub places: usize,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Conversion {
    pub family: String,
    pub units: Vec<UnitGroup>,
    pub values: Vec<Vec<String>>,
    pub width: f32,
    pub row_height: f32,
    pub font_size: f32,
    pub capacities: bool,
}
pub const FAMILIES: &[&str] = &[
    "Longueur",
    "Aire",
    "Volume",
    "Volume et contenance",
    "Contenance",
    "Masse",
    "Durée",
    "Énergie",
    "Puissance",
    "Tension",
    "Intensité",
    "Fréquence",
    "Pression",
    "Personnalisé",
];
impl Default for Conversion {
    fn default() -> Self {
        Self::preset("Longueur")
    }
}
impl Conversion {
    pub fn preset(family: &str) -> Self {
        let (names, places): (&[&str], usize) = match family {
            "Aire" => (&["km²", "hm²", "dam²", "m²", "dm²", "cm²", "mm²"], 2),
            "Volume" => (&["km³", "hm³", "dam³", "m³", "dm³", "cm³", "mm³"], 3),
            "Volume et contenance" => (&["m³", "dm³", "cm³", "mm³"], 3),
            "Contenance" => (&["kL", "hL", "daL", "L", "dL", "cL", "mL"], 1),
            "Masse" => (
                &[
                    "t", "100 kg", "10 kg", "kg", "hg", "dag", "g", "dg", "cg", "mg",
                ],
                1,
            ),
            "Durée" => (&["j", "h", "min", "s"], 1),
            "Énergie" => (&["MJ", "kJ", "J", "mJ"], 3),
            "Puissance" => (&["MW", "kW", "W", "mW"], 3),
            "Tension" => (&["kV", "V", "mV"], 3),
            "Intensité" => (&["A", "mA", "µA"], 3),
            "Fréquence" => (&["MHz", "kHz", "Hz"], 3),
            "Pression" => (&["bar", "hPa", "Pa"], 1),
            "Personnalisé" => (&["Unité 1", "Unité 2", "Unité 3"], 1),
            _ => (&["km", "hm", "dam", "m", "dm", "cm", "mm"], 1),
        };
        let mut units: Vec<_> = names
            .iter()
            .map(|s| UnitGroup {
                label: (*s).into(),
                places,
            })
            .collect();
        if family == "Durée" {for (i,u)in units.iter_mut().enumerate(){u.places=if i==0{3}else{2};}}
        if family == "Pression" {
            units[1].places = 3;
            units[2].places = 2;
        }
        let cols = units.iter().map(|u| u.places).sum();
        Self {
            family: family.into(),
            units,
            values: vec![vec![String::new(); cols]; 4],
            width: 450.,
            row_height: 30.,
            font_size: 14.,
            capacities: family == "Volume et contenance",
        }
    }
    pub fn columns(&self) -> usize {
        self.units.iter().map(|u| u.places).sum()
    }
    pub fn header_rows(&self) -> usize {
        if self.capacities || self.units.iter().any(|u| u.places > 1) {
            2
        } else {
            1
        }
    }
    pub fn add_custom_unit(&mut self)->Result<(),String>{if self.units.len()>=16||self.columns()>=48{return Err("16 unités maximum.".into());}let mut n=self.units.len()+1;while self.units.iter().any(|u|u.label==format!("Unité {n}")){n+=1;}self.units.push(UnitGroup{label:format!("Unité {n}"),places:1});for row in &mut self.values{row.push(String::new());}Ok(())}
    pub fn remove_unit(&mut self,index:usize)->Result<(),String>{
        if self.units.len()<=2 || index>=self.units.len(){return Err("Garde au moins deux unités.".into());}
        let start=self.units[..index].iter().map(|u|u.places).sum::<usize>();let end=start+self.units[index].places;
        if self.values.iter().any(|row|row[start..end].iter().any(|v|!v.trim().is_empty())){return Err("Vide cette unité avant de l’enlever.".into());}
        self.units.remove(index);for row in &mut self.values{row.drain(start..end);}Ok(())
    }
    pub fn restore_unit(&mut self,label:&str)->Result<(),String>{
        let preset=Self::preset(&self.family);let ordinal=preset.units.iter().position(|u|u.label==label).ok_or("Unité inconnue")?;
        if self.units.iter().any(|u|u.label==label){return Err("Cette unité est déjà présente.".into());}
        let unit=preset.units[ordinal].clone();let index=self.units.iter().position(|u|preset.units.iter().position(|p|p.label==u.label).unwrap_or(999)>ordinal).unwrap_or(self.units.len());
        let start=self.units[..index].iter().map(|u|u.places).sum::<usize>();for row in &mut self.values{row.splice(start..start,std::iter::repeat_n(String::new(),unit.places));}self.units.insert(index,unit);Ok(())
    }
    /// Restore the next missing scale unit in canonical order; never duplicate a column.
    pub fn next_unit(&self)->Option<String>{
        Self::preset(&self.family).units.into_iter().find(|u|!self.units.iter().any(|v|v.label==u.label)).map(|u|u.label)
    }
    pub fn add_next_unit(&mut self)->Result<(),String>{
        if self.family=="Personnalisé" {return self.add_custom_unit();}
        let label=self.next_unit().ok_or("Toutes les unités sont déjà présentes.")?;
        self.restore_unit(&label)
    }
    pub fn next_edge_unit(&self,left:bool)->Option<String>{
        let preset=Self::preset(&self.family);
        let edge=if left{self.units.first()}else{self.units.last()}?;
        let i=preset.units.iter().position(|u|u.label==edge.label)?;
        let index=if left{i.checked_sub(1)?}else{i+1};
        preset.units.get(index).filter(|u|!self.units.iter().any(|v|v.label==u.label)).map(|u|u.label.clone())
    }
    pub fn extend_edge(&mut self,left:bool)->Result<(),String>{
        if self.family=="Personnalisé"{self.add_custom_unit()?;if left{if let Some(unit)=self.units.pop(){self.units.insert(0,unit);for row in &mut self.values{if let Some(v)=row.pop(){row.insert(0,v);}}}}return Ok(());}
        let label=self.next_edge_unit(left).ok_or("Fin de l’échelle des unités")?;self.restore_unit(&label)
    }
    pub fn can_remove_edge(&self,left:bool)->bool{
        if self.units.len()<=2{return false;}
        let places=if left{self.units.first()}else{self.units.last()}.map(|u|u.places).unwrap_or(0);
        self.values.iter().all(|row|if left{row.iter().take(places).all(|v|v.trim().is_empty())}else{row.iter().rev().take(places).all(|v|v.trim().is_empty())})
    }
    pub fn can_remove_last(&self)->bool{
        self.units.len()>2 && self.values.iter().all(|r|r[r.len()-self.units.last().unwrap().places..].iter().all(|v|v.trim().is_empty()))
    }
    pub fn resize_rows(&mut self, rows: usize) {
        let cols = self.columns();
        self.values.resize_with(rows, || vec![String::new(); cols]);
        for row in &mut self.values {
            row.resize(cols, String::new());
        }
    }
    pub fn hint(&self) -> &str {
        if self.family == "Durée" {
            "Les durées ne sont pas décimales : 1 j = 24 h, 1 h = 60 min, 1 min = 60 s."
        } else {
            "Un chiffre par case. Le tableau ne calcule et ne complète aucune réponse."
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Model {
    Proportion(Proportion),
    Conversion(Conversion),
}

fn dimensions(width: f32, height: f32, size: f32) -> Result<(), String> {
    if !width.is_finite()
        || !(100. ..=1100.).contains(&width)
        || !height.is_finite()
        || !(24. ..=90.).contains(&height)
        || !size.is_finite()
        || !(10. ..=26.).contains(&size)
    {
        return Err("Choisis une taille lisible : largeur de 4 à 38 cm, lignes de 24 à 90 points et texte de 10 à 26 points.".into());
    }
    if height < size * 1.5 {
        return Err("Augmente la hauteur des cases pour conserver la taille du texte.".into());
    }
    Ok(())
}
impl Model {
    pub fn width(&self) -> f32 {
        match self {
            Self::Proportion(p) => p.width,
            Self::Conversion(c) => c.width,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Proportion(p) => {
                dimensions(p.width, p.row_height, p.font_size)?;
                if p.values.len() != 2
                    || !(2..=12).contains(&p.values[0].len())
                    || p.values[1].len() != p.values[0].len()
                    || (!p.column_weights.is_empty()&&(p.column_weights.len()!=p.values[0].len()||p.column_weights.iter().any(|w|!w.is_finite()||*w<=0.)))
                    || p.link_colors.len()>6
                    || p.links.len() > 6
                    || p.bubble_positions.len() > 6
                    || p.bubble_positions
                        .iter()
                        .flatten()
                        .any(|v| v.iter().any(|n| !n.is_finite() || !(0.0..=1.0).contains(n)))
                    || p.row_operation.chars().count() > 10
                    || p.row_bubble_position.is_some_and(|v| {
                        v.iter().any(|n| !n.is_finite() || !(0.0..=1.0).contains(n))
                    })
                {
                    return Err("Deux lignes, 2 à 12 colonnes et 6 bulles maximum.".into());
                }
                let n = p.values[0].len();
                for link in &p.links {
                    match link {
                        ColumnLink::Operation { from, to, label }
                            if *from < n
                                && *to < n
                                && from != to
                                && !label.trim().is_empty()
                                && label.chars().count() <= 10 => {}
                        ColumnLink::Sum { first, second, to } | ColumnLink::Difference { first, second, to }
                            if *first < n
                                && *second < n
                                && *to < n
                                && first != second
                                && first != to
                                && second != to => {}
                        _ => {
                            return Err(
                                "Vérifie les colonnes de départ et d’arrivée de chaque bulle."
                                    .into(),
                            );
                        }
                    }
                }
                let cell = (p.width
                    - if p.row_operation.trim().is_empty() {
                        0.
                    } else {
                        82.
                    })
                    / n as f32;
                if cell < 42. || p.column_widths().iter().any(|w|*w<41.99) {
                    return Err(
                        "Élargis le tableau ou passe en paysage pour conserver des cases lisibles."
                            .into(),
                    );
                }
                for value in p.values.iter().flatten() {
                    if value.chars().count() > 24
                        || value.chars().count() as f32 * p.font_size * 0.58 > cell - 8.
                    {
                        return Err("Une valeur dépasse la largeur de sa case. Élargis le tableau sans réduire le texte.".into());
                    }
                }
            }
            Self::Conversion(c) => {
                dimensions(c.width, c.row_height, c.font_size)?;
                if !(2..=16).contains(&c.units.len())
                    || c.units.iter().any(|u| {
                        u.label.trim().is_empty()
                            || u.label.chars().count() > 12
                            || !(1..=3).contains(&u.places)
                    })
                    || !(1..=64).contains(&c.values.len())
                    || c.columns() > 48
                {
                    return Err(
                        "Choisis 2 à 16 unités, 1 à 3 cases par unité et 1 à 64 lignes.".into(),
                    );
                }
                if c.values.iter().any(|r| {
                    r.len() != c.columns()
                        || r.iter().any(|v| {
                            (!((v.len()==2)&&v.ends_with(',')&&v.as_bytes()[0].is_ascii_digit())&&v.chars().count() > if c.family == "Durée" { 4 } else { 1 })
                                || v.chars().any(|ch| {
                                    !ch.is_ascii_digit()
                                        && !matches!(ch, ',' | '.' | '−' | '-' | '+' | ' ')
                                })
                        })
                }) {
                    return Err(
                        "Un chiffre ou une virgule par case ; jusqu’à quatre chiffres pour une durée."
                            .into(),
                    );
                }
                if (c.width / c.columns() as f32) < c.font_size * 0.7 + 8. {
                    return Err("Le tableau est trop étroit. Augmente sa largeur ou passe en paysage ; la police ne sera pas réduite.".into());
                }
                if c.capacities
                    && (c.units.iter().any(|u|!matches!(u.label.as_str(),"m³"|"dm³"|"cm³"|"mm³") || u.places!=3))
                {
                    return Err("L’équivalence volume/contenance nécessite les groupes m³, dm³, cm³, mm³ à trois cases.".into());
                }
            }
        }
        Ok(())
    }
    pub fn table(&self) -> Result<Table, String> {
        self.validate()?;
        let mut table = match self {
            Self::Proportion(p) => proportion_table(p),
            Self::Conversion(c) => conversion_table(c),
        };
        table.props.caption = Some(
            match self {
                Self::Proportion(_) => "Tableau de proportionnalité",
                Self::Conversion(_) => "Tableau de conversion",
            }
            .into(),
        );
        table.props.description = Some(format!(
            "{PREFIX}{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ));
        Ok(table)
    }
}
fn blank_table(rows: usize, cols: usize, width: f32, height: f32, size: f32) -> Table {
    let mut t = Table::new(rows, cols, width);
    t.props.style = None;
    t.props.fixed = true;
    t.props.geometry_locked = false;
    t.props.width = Some(width);
    t.props.cell_margins = Some([0.; 4]);
    for row in &mut t.rows {
        row.props.height = Some(height);
        row.props.height_rule = HeightRule::AtLeast;
        row.props.cant_split = true;
        for cell in &mut row.cells {
            cell.props.valign = Some(VAlign::Center);
            cell.props.margins = Some([0.; 4]);
            let mut border = Border::single(0.7);
            border.color = Some(Rgb(150, 170, 197));
            cell.props.borders = Some(Borders::all(border));
            cell.blocks = vec![para_block(cell_text("", size, false))];
        }
    }
    t
}
fn cell_text(s: &str, size: f32, bold: bool) -> Paragraph {
    let mut p = crate::core::text(s, size, bold, INK);
    p.props.align = Some(Align::Center);
    p.props.space_before = Some(0.);
    p.props.space_after = Some(0.);
    p
}
fn conversion_table(c: &Conversion) -> Table {
    let columns = c.columns();
    let headers = c.header_rows();
    let mut t = blank_table(
        c.values.len() + headers,
        columns,
        c.width,
        c.row_height,
        c.font_size,
    );
    let prototype = t.rows[0].cells[0].clone();
    t.rows[0].cells.clear();
    for unit in &c.units {
        let mut cell = prototype.clone();
        cell.props.span = unit.places as u32;
        cell.props.shading = Some(Rgb(230, 240, 254));
        cell.blocks = vec![para_block(cell_text(&unit.label, 12., true))];
        t.rows[0].cells.push(cell);
    }
    t.rows[0].props.header = true;
    if headers == 2 {
        t.rows[1].props.header = true;
    }
    let capacities = ["", "", "kL", "hL", "daL", "L", "dL", "cL", "mL", "", "", ""];
    let mut at = 0;
    for (group, unit) in c.units.iter().enumerate() {
        for place in 0..unit.places {
            let caption = if c.capacities {
                let group_start=match unit.label.as_str(){"m³"=>0,"dm³"=>3,"cm³"=>6,"mm³"=>9,_=>0};
                capacities[group_start+place]
            } else {
                match (unit.places, place) {
                    (3, 0) => "c",
                    (3, 1) | (2, 0) => "d",
                    _ => "u",
                }
            };
            if headers == 2 {
                t.rows[1].cells[at].blocks = vec![para_block(cell_text(caption, 10., false))];
            }
            for row in t.rows.iter_mut().skip(headers) {
                row.cells[at].props.shading = Some(if group % 2 == 0 {
                    Rgb(247, 250, 255)
                } else {
                    Rgb(255, 255, 255)
                });
            }
            at += 1;
        }
    }
    for (r, values) in c.values.iter().enumerate() {
        for (col, value) in values.iter().enumerate() {
            let p=cell_text(value,c.font_size,false);
            let p=if value.len()==2&&value.ends_with(',')&&value.as_bytes()[0].is_ascii_digit(){crate::digit_grid::edge_comma(&p,value.chars().next().unwrap(),t.grid[col])}else{p};
            t.rows[r+headers].cells[col].blocks=vec![para_block(p)];
        }
    }
    t
}
fn line(items: &mut Vec<GraphicItem>, segs: Vec<PathSeg>) {
    items.push(GraphicItem::Path {
        segs,
        fill: None,
        stroke: Some(BLUE),
        stroke_width: 1.4,
    });
}
fn bubble(items: &mut Vec<GraphicItem>, x: f32, y: f32, label: String) {
    items.push(GraphicItem::Shape {
        rect: [x - 33., y - 11., 66., 22.],
        kind: ShapeKind::RoundedRectangle,
        fill: Some(Rgb(235, 243, 255)),
        stroke: Some(BLUE),
        stroke_width: 1.,
    });
    items.push(GraphicItem::Text {
        rect: [x - 31., y - 8., 62., 18.],
        text: label,
        size: 11.,
        color: BLUE,
        bold: true,
        align: TextAlign::Center,
        font: Some("Arial".into()),
    });
}
fn graphic(items: Vec<GraphicItem>, w: f32, h: f32) -> Arc<Block> {
    let object = InlineObject::Graphic {
        w,
        h,
        alt: "Bulles d’opérations à compléter, sans calcul automatique".into(),
        float: Float::default(),
        graphic: Arc::new(Graphic {
            kind: GraphicKind::Diagram,
            items,
            w,
            h,
            ..Default::default()
        }),
    };
    let mut paragraph = cell_text("", 12., false);
    paragraph
        .insert_object(0, object, &wordcraft_doc::CharProps::default())
        .expect("An empty paragraph accepts its first inline object");
    paragraph.props.line_spacing = Some(wordcraft_doc::props::LineSpacing::Exactly(h));
    para_block(paragraph)
}

fn tint(items:&mut[GraphicItem],c:[u8;3]){let color=Rgb(c[0],c[1],c[2]);for i in items{match i{GraphicItem::Path{stroke,..}=>*stroke=Some(color),GraphicItem::Shape{stroke,fill,..}=>{*stroke=Some(color);if fill.is_some(){*fill=Some(Rgb((c[0]as u16/8+223).min(255)as u8,(c[1]as u16/8+223).min(255)as u8,(c[2]as u16/8+223).min(255)as u8));}},GraphicItem::Text{color:ink,..}=>*ink=color,_=>{}}}}
impl Proportion {
    pub fn column_widths(&self)->Vec<f32>{let n=self.values[0].len();let weights=if self.column_weights.len()==n{self.column_weights.clone()}else{vec![1.;n]};let sum=weights.iter().sum::<f32>().max(0.01);weights.iter().map(|w|self.data_width()*w/sum).collect()}
    pub fn column_center(&self,c:usize)->f32{let w=self.column_widths();w.iter().take(c).sum::<f32>()+w[c]/2.}
    pub fn column_at(&self,x:f32)->usize{let mut edge=0.;for(c,w)in self.column_widths().iter().enumerate(){edge+=w;if x<edge{return c;}}self.values[0].len()-1}
    pub fn resize_boundary(&mut self,c:usize,x:f32)->bool{let mut w=self.column_widths();if c+1>=w.len()||!x.is_finite(){return false;}let start=w.iter().take(c).sum::<f32>();let pair=w[c]+w[c+1];if pair<84.{return false;}w[c]=(x-start).clamp(42.,pair-42.);w[c+1]=pair-w[c];self.column_weights=w;true}
    pub fn link_color(&self,i:usize)->[u8;3]{self.link_colors.get(i).copied().unwrap_or([40,99,206])}
    pub fn data_width(&self) -> f32 {
        self.width
            - if self.row_operation.trim().is_empty() {
                0.
            } else {
                82.
            }
    }
    pub fn annotation_height(&self) -> f32 {
        self.links.len() as f32 * 46.
    }
    pub fn bubble_center(&self, index: usize) -> [f32; 2] {
        let width = self.data_width();
        if let Some(Some([x, y])) = self.bubble_positions.get(index) {
            return [
                34. + x.clamp(0., 1.) * (width - 68.).max(0.),
                14. + y.clamp(0., 1.) * (self.annotation_height() - 28.).max(0.),
            ];
        }
        let (start, end) = match self.links[index] {
            ColumnLink::Operation { from, to, .. } => {
                (self.column_center(from), self.column_center(to))
            }
            ColumnLink::Sum { first, second, to } | ColumnLink::Difference { first, second, to } => (
                (self.column_center(first)+self.column_center(second))/2.,
                self.column_center(to),
            ),
        };
        [
            ((start + end) / 2.).clamp(34., width - 34.),
            index as f32 * 46. + 18.,
        ]
    }
    pub fn move_bubble(&mut self, index: usize, x: f32, y: f32) -> bool {
        if index >= self.links.len() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let width = self.data_width();
        let height = self.annotation_height();
        self.bubble_positions.resize(self.links.len(), None);
        self.bubble_positions[index] = Some([
            ((x - 34.) / (width - 68.).max(1.)).clamp(0., 1.),
            ((y - 14.) / (height - 28.).max(1.)).clamp(0., 1.),
        ]);
        true
    }
    pub fn row_bubble_center(&self) -> [f32; 2] {
        let [x, y] = self.row_bubble_position.unwrap_or([0.5, 0.5]);
        [
            self.data_width() + 34. + x * 14.,
            self.annotation_height() + 14. + y * (self.row_height * 2. - 28.).max(0.),
        ]
    }
    pub fn move_row_bubble(&mut self, x: f32, y: f32) -> bool {
        if !x.is_finite() || !y.is_finite() || self.row_operation.trim().is_empty() {
            return false;
        }
        self.row_bubble_position = Some([
            ((x - self.data_width() - 34.) / 14.).clamp(0., 1.),
            ((y - self.annotation_height() - 14.) / (self.row_height * 2. - 28.).max(1.))
                .clamp(0., 1.),
        ]);
        true
    }
    pub fn remove_bubble(&mut self, index: usize) {
        if index < self.links.len() {
            self.links.remove(index);
            if index<self.link_colors.len(){self.link_colors.remove(index);}
            if index < self.bubble_positions.len() {
                self.bubble_positions.remove(index);
            }
        }
    }
}

fn proportion_table(p: &Proportion) -> Table {
    let side = if p.row_operation.trim().is_empty() {
        0.
    } else {
        82.
    };
    let data_width = p.width - side;
    let columns = p.values[0].len();
    let mut data = blank_table(2, columns, data_width, p.row_height, p.font_size);
    data.grid=p.column_widths();for row in &mut data.rows{for(c,cell)in row.cells.iter_mut().enumerate(){cell.props.width=Some(data.grid[c]);}}
    data.props.description = Some("ecrinator-math-grid-v1".into());
    for (r, values) in p.values.iter().enumerate() {
        for (c, value) in values.iter().enumerate() {
            data.rows[r].cells[c].blocks = vec![para_block(cell_text(value, p.font_size, false))];
        }
    }
    let mut outer = blank_table(1, if side > 0. { 2 } else { 1 }, p.width, 24., p.font_size);
    outer.grid = if side > 0. {
        vec![data_width, side]
    } else {
        vec![data_width]
    };
    outer.props.borders = Some(Borders::all(Border::default()));
    for (index, cell) in outer.rows[0].cells.iter_mut().enumerate() {
        cell.props.width = Some(outer.grid[index]);
        cell.props.borders = Some(Borders::all(Border::default()));
        cell.props.valign = Some(VAlign::Top);
    }
    let mut left = vec![];
    let mut items = vec![];
    let annotation_height = p.links.len() as f32 * 46.;
    for (lane, link) in p.links.iter().enumerate() {
        let color_start=items.len();
        let bottom = annotation_height - 3.;
        let (sources, target, label) = match link {
            ColumnLink::Operation { from, to, label } => (vec![*from], *to, label.clone()),
            ColumnLink::Sum { first, second, to } | ColumnLink::Difference { first, second, to } => (
                vec![*first, *second],
                *to,
                if matches!(link,ColumnLink::Difference{..}){"−".into()}else{"+".into()},
            ),
        };
        let end = p.column_center(target);
        let [middle, y] = p.bubble_center(lane);
        for source in sources {
            let x = p.column_center(source);
            line(
                &mut items,
                vec![
                    PathSeg::Move(x, bottom),
                    PathSeg::Cubic(x, y - 10., middle, y - 10., middle, y),
                ],
            );
        }
        line(
            &mut items,
            vec![
                PathSeg::Move(middle, y),
                PathSeg::Cubic(end, y - 10., end, y + 6., end, bottom),
                PathSeg::Move(end - 3., bottom - 5.),
                PathSeg::Line(end, bottom),
                PathSeg::Line(end + 3., bottom - 5.),
            ],
        );
        bubble(&mut items, middle, y, label);
        tint(&mut items[color_start..],p.link_color(lane));
    }
    let mut mirrored=items.clone();
    for item in &mut mirrored {match item {
        GraphicItem::Path{segs,..}=>for seg in segs {match seg {PathSeg::Move(_,y)|PathSeg::Line(_,y)=>*y=annotation_height-*y,PathSeg::Cubic(_,y1,_,y2,_,y3)=>{*y1=annotation_height-*y1;*y2=annotation_height-*y2;*y3=annotation_height-*y3;},PathSeg::Close=>{}}},
        GraphicItem::Shape{rect,..}|GraphicItem::Text{rect,..}|GraphicItem::Image{rect,..}=>rect[1]=annotation_height-rect[1]-rect[3],
    }}
    if !p.links.is_empty() {left.push(graphic(items,data_width,annotation_height));}
    left.push(Arc::new(Block::Table(data)));
    if !p.links.is_empty(){left.push(graphic(mirrored,data_width,annotation_height));}
    left.push(para_block(cell_text("", 1., false)));
    outer.rows[0].cells[0].blocks = left;
    if side > 0. {
        let h = p.row_height * 2.;
        let mut items = vec![];
        let (a, b) = if p.row_reverse {
            (1.5 * p.row_height, p.row_height / 2.)
        } else {
            (p.row_height / 2., 1.5 * p.row_height)
        };
        let a = a + annotation_height;
        let b = b + annotation_height;
        let [x, y] = p.row_bubble_center();
        let x = x - data_width;
        line(
            &mut items,
            vec![
                PathSeg::Move(0., a),
                PathSeg::Cubic(x, a, x, y, x, y),
                PathSeg::Cubic(x, b, 25., b, 0., b),
                PathSeg::Move(5., b - 3.),
                PathSeg::Line(0., b),
                PathSeg::Line(5., b + 3.),
            ],
        );
        bubble(&mut items, x, y, p.row_operation.clone());
        tint(&mut items,p.row_color.unwrap_or([40,99,206]));
        let block = graphic(items, side, h + annotation_height);
        let mut paragraph = block.as_para().unwrap().clone();
        paragraph.props.space_before = Some(0.);
        outer.rows[0].cells[1].blocks = vec![para_block(paragraph)];
    }
    outer
}

pub fn selected(s: &Session) -> Option<(Path, Model)> {
    let mut path = s.sel.focus.path.0.clone();
    if s.doc.table(s.sel.focus.story,&Path(path.clone())).is_some(){path.extend([0,0,0]);}
    while path.len() >= 4 {
        path.truncate(path.len() - 3);
        let p = Path(path.clone());
        let table = s.doc.table(s.sel.focus.story, &p)?;
        let Some(text) = table
            .props
            .description
            .as_deref()
            .and_then(|d| d.strip_prefix(PREFIX))
        else {
            continue;
        };
        if text.len() > 128_000 {
            return None;
        }
        let mut model: Model = serde_json::from_str(text).ok()?;
        model.validate().ok()?;
        match &mut model {
            Model::Proportion(m) => {
                let data = table
                    .rows
                    .first()?
                    .cells
                    .first()?
                    .blocks
                    .iter()
                    .find_map(|b| b.as_table())?;
                if data.rows.len() != 2 || data.cols() != m.values[0].len() {
                    return None;
                }
                if data.grid.windows(2).any(|w|(w[0]-w[1]).abs()>0.01){m.column_weights=data.grid.clone();}
                for (r, row) in data.rows.iter().enumerate() {
                    for (c, cell) in row.cells.iter().enumerate() {
                        m.values[r][c] = cell
                            .blocks
                            .iter()
                            .map(|b| {
                                let p = b.as_para()?;
                                if !p.objects.is_empty() {
                                    return None;
                                }
                                Some(p.plain_text())
                            })
                            .collect::<Option<Vec<_>>>()?
                            .join("\n");
                    }
                }
            }
            Model::Conversion(m) => {
                if table.rows.len() != m.values.len() + m.header_rows() {return None;}
                if table.rows.first()?.cells.len()!=m.units.len(){return None;}
                for (unit,cell)in m.units.iter_mut().zip(&table.rows[0].cells){unit.label=cell.blocks.iter().map(|b|{let p=b.as_para()?;p.objects.is_empty().then(||p.plain_text())}).collect::<Option<Vec<_>>>()?.join("");}
                for (r, row) in table.rows.iter().skip(m.header_rows()).enumerate() {
                    if row.cells.len() != m.columns() {
                        return None;
                    }
                    for (c, cell) in row.cells.iter().enumerate() {
                        m.values[r][c] = cell
                            .blocks
                            .iter()
                            .map(|b| {
                                let p = b.as_para()?;
                                if !p.objects.is_empty() {
                                    return None;
                                }
                                Some(p.plain_text().replace('\t',""))
                            })
                            .collect::<Option<Vec<_>>>()?
                            .join("\n");
                    }
                }
            }
        }
        return Some((p, model));
    }
    None
}
pub fn apply(s: &mut Session, model: &Model) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let table = model.table()?;
    let sections = s.doc.sections();
    let index = s
        .doc
        .section_index_of(s.sel.focus.path.0.first().copied().unwrap_or(0) as usize);
    let available = sections
        .get(index)
        .map(|(_, p)| p.text_width())
        .unwrap_or(468.);
    if model.width() > available + 1. {
        return Err("Le tableau dépasse la zone d’écriture. Passe en paysage ou choisis une largeur plus petite ; le texte ne sera pas réduit.".into());
    }
    let existing = selected(s);
    if existing
        .as_ref()
        .is_some_and(|(_, old)| std::mem::discriminant(old) != std::mem::discriminant(model))
    {
        return Err("Place le curseur hors de l’autre tableau pour insérer ce modèle.".into());
    }
    let snapshot = s.edit_snapshot();
    s.checkpoint("Créer ou modifier un tableau de mathématiques");
    let result = (|| {
        let at = if let Some((path, _)) = existing {
            *s.doc
                .table_mut(s.sel.focus.story, &path)
                .map_err(|e| e.to_string())? = table;
            Pos {
                story: s.sel.focus.story,
                path,
                off: 0,
            }
        } else {
            let focus = s.sel.focus.clone();
            let at = if focus.path.0.len() == 1 {
                s.doc.split_paragraph(&focus).map_err(|e| e.to_string())?
            } else {
                return Err(
                    "Place le curseur hors d’un autre tableau pour insérer ce modèle.".into(),
                );
            };
            let index = at.path.last();
            s.doc
                .container_mut(at.story, &at.path)
                .map_err(|e| e.to_string())?
                .insert(index, Arc::new(Block::Table(table)));
            at
        };
        let mut path = at.path.0.clone();
        match model {
            Model::Conversion(c) => path.extend([c.header_rows() as u32, 0, 0]),
            Model::Proportion(p) => path.extend([0, 0, u32::from(!p.links.is_empty()), 0, 0, 0]),
        };
        s.sel = Selection::caret(Pos {
            story: at.story,
            path: Path(path),
            off: 0,
        });
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(snapshot)
    }
    result
}
/// Append an empty working row without rebuilding or flattening existing cells.
pub fn add_conversion_row(s: &mut Session) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let (path, Model::Conversion(mut model)) =
        selected(s).ok_or("Clique dans un tableau de conversion.")?
    else {
        return Err("Clique dans un tableau de conversion.".into());
    };
    if model.values.len() >= 64 {
        return Err("Ce tableau contient déjà 64 lignes.".into());
    }
    model.values.push(vec![String::new(); model.columns()]);
    let template = Model::Conversion(model.clone())
        .table()?
        .rows
        .pop()
        .ok_or("Ligne vide indisponible")?;
    let description = format!(
        "{PREFIX}{}",
        serde_json::to_string(&Model::Conversion(model.clone())).map_err(|e| e.to_string())?
    );
    let snapshot = s.edit_snapshot();
    s.checkpoint("Ajouter une ligne de conversion");
    let result = (|| {
        let table = s
            .doc
            .table_mut(s.sel.focus.story, &path)
            .map_err(|e| e.to_string())?;
        table.rows.push(template);
        table.props.description = Some(description);
        let mut focus = path.0;
        focus.extend([(model.header_rows() + model.values.len() - 1) as u32, 0, 0]);
        s.sel = Selection::caret(Pos {
            story: s.sel.focus.story,
            path: Path(focus),
            off: 0,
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

/// Only an empty final row may be removed; pupils' entries are never discarded.
pub fn remove_conversion_row(s:&mut Session)->Result<(),String>{
 let(path,Model::Conversion(mut model))=selected(s).ok_or("Clique dans le tableau de conversion")? else{return Err("Clique dans le tableau de conversion".into());};
 if model.values.len()<=1||model.values.last().is_none_or(|r|r.iter().any(|v|!v.trim().is_empty())){return Err("Vide la dernière ligne avant de l’enlever.".into());}
 model.values.pop();apply(s,&Model::Conversion(model))?;let _=path;Ok(())
}
