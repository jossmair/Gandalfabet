//! Editable operation scaffolds. No arithmetic evaluation or answer generation.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wordcraft_doc::{
    Block, Path, Pos, Table, para_block,
    props::{Align, Border, Borders, HeightRule, Rgb, VAlign},
};
use wordcraft_engine::{Selection, Session};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}
impl Operation {
    pub const ALL: [Self; 4] = [Self::Add, Self::Subtract, Self::Multiply, Self::Divide];
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "−",
            Self::Multiply => "×",
            Self::Divide => "÷",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Add => "Addition",
            Self::Subtract => "Soustraction",
            Self::Multiply => "Multiplication",
            Self::Divide => "Division",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calculation {
    pub operation: Operation,
    pub a: String,
    pub b: String,
    pub columns: u8,
    pub blank_rows: u8,
    pub grid: bool,
    #[serde(default)]
    pub division_sign: bool,
    #[serde(default)]
    pub carries: bool,
    #[serde(default)]
    pub dys: bool,
}
impl Default for Calculation {
    fn default() -> Self {
        Self {
            operation: Operation::Add,
            a: String::new(),
            b: String::new(),
            columns: 8,
            blank_rows: 5,
            grid: true,
            division_sign: true,
            carries:false,
            dys:false,
        }
    }
}
pub const DESIGN: &str = "ecrinator-operation-scaffold-v1";
fn number(text: &str) -> Result<String, String> {
    let s = text.trim().replace('.', ",").replace('-', "−");
    let digits = s.strip_prefix('−').unwrap_or(&s);
    if s.chars().count() > 18
        || digits.chars().filter(|c| *c == ',').count() > 1
        || !digits.chars().all(|c| c.is_ascii_digit() || c == ',')
        || (!s.is_empty() && !digits.chars().any(|c| c.is_ascii_digit()))
    {
        return Err("Écris un entier ou un décimal avec une virgule, ou laisse le champ vide (18 caractères maximum).".into());
    }
    Ok(s)
}
fn fraction_len(s: &str) -> usize {
    s.split_once(',').map_or(0, |(_, f)| f.chars().count())
}
fn border(width: f32, color: Rgb) -> Border {
    Border {
        color: Some(color),
        ..Border::single(width)
    }
}
impl Calculation {
    pub fn school(dys:bool)->Self{Self{carries:true,dys,..Default::default()}}
    /// Split pasted expressions, or switch to the next field on an operator.
    pub fn split_input(&mut self) -> bool {
        let input = self.a.trim();
        let Some((at, sign)) = input.char_indices().skip(1)
            .find(|(_, ch)| "+-−xX*×/:÷".contains(*ch)) else { return false };
        let left = input[..at].trim();
        let right = input[at+sign.len_utf8()..].trim();
        if number(left).is_err() || number(right).is_err() { return false; }
        self.operation = match sign {
            '+' => Operation::Add,
            '-' | '−' => Operation::Subtract,
            'x' | 'X' | '*' | '×' => Operation::Multiply,
            _ => Operation::Divide,
        };
        self.b = right.to_owned();
        self.a = left.to_owned();
        true
    }
    pub fn validate(&self) -> Result<(), String> {
        number(&self.a)?;
        let divisor = number(&self.b)?;
        if self.operation == Operation::Divide && !divisor.is_empty()
            && !divisor.bytes().any(|b| matches!(b,b'1'..=b'9')) {
            return Err("Le diviseur ne peut pas être zéro.".into());
        }
        if !(3..=18).contains(&self.columns) || !(2..=12).contains(&self.blank_rows) {
            return Err("Choisis 3 à 18 cases et 2 à 12 lignes à remplir.".into());
        }
        Ok(())
    }
    pub fn table(&self) -> Result<Table, String> {
        self.validate()?;
        let a = number(&self.a)?;
        let b = number(&self.b)?;
        let (a, b) = if matches!(self.operation, Operation::Add | Operation::Subtract) {
            let decimals = fraction_len(&a).max(fraction_len(&b));
            let pad = |s: &str| {
                if s.is_empty() {
                    return String::new();
                }
                let missing = decimals - fraction_len(s);
                format!("{}{}", s, " ".repeat(missing))
            };
            (pad(&a), pad(&b))
        } else {
            (a, b)
        };
        let digits = (self.columns as usize)
            .max(a.chars().filter(|c|*c!=',').count())
            .max(b.chars().filter(|c|*c!=',').count());
        let division = self.operation == Operation::Divide;
        let cols = if division { digits * 2 + if self.division_sign{2}else{1} } else { digits + 1 };
        let rows = self.blank_rows as usize + if division { 1 } else { 3 };
        let cell = (450. / cols as f32).min(26.);
        let mut t = Table::new(rows, cols, cell * cols as f32);
        t.props.style = None;
        t.props.width = Some(cell * cols as f32);
        t.props.fixed = true;
        t.props.geometry_locked = false;
        t.props.align = Some(Align::Left);
        t.props.caption = Some(format!("Opération posée · {}", self.operation.label()));
        t.props.description = Some(format!(
            "{DESIGN}:{}",
            serde_json::to_string(self).map_err(|e| e.to_string())?
        ));
        t.props.cell_margins = Some([2., 0., 2., 0.]);
        let blank = Border::default();
        t.props.borders = Some(Borders::all(blank));
        for row in &mut t.rows {
            row.props.height = Some(29.);
            row.props.height_rule = HeightRule::AtLeast;
            row.props.cant_split = true;
            for cell in &mut row.cells {
                cell.props.margins = Some([2., 0., 2., 0.]);
                cell.props.valign = Some(VAlign::Center);
                cell.props.no_wrap = true;
                cell.props.borders = Some(Borders::all(if self.grid {
                    border(0.4, Rgb(219, 230, 243))
                } else {
                    blank
                }));
                let mut p = crate::core::text("", 18., false, Rgb(30, 49, 73));
                p.props.align = Some(Align::Center);
                p.props.space_before = Some(0.);
                p.props.space_after = Some(0.);
                p.props.line_spacing = Some(wordcraft_doc::props::LineSpacing::Multiple(1.));
                cell.blocks = vec![para_block(p)];
            }
        }
        let mut put = |r: usize, start: usize, s: &str| {
            let mut col=start;
            for ch in s.chars() {
                if ch==','&&col>start{let at=col-1;let old=t.rows[r].cells[at].blocks[0].as_para().unwrap();let n=old.plain_text().chars().next().unwrap();let p=crate::digit_grid::edge_comma(old,n,t.grid[at]);t.rows[r].cells[at].blocks=vec![para_block(p)];continue;}
                let mut p = crate::core::text(&ch.to_string(), 18., false, Rgb(30, 49, 73));
                p.props.align = Some(Align::Center);
                p.props.space_before = Some(0.);
                p.props.space_after = Some(0.);
                p.props.line_spacing = Some(wordcraft_doc::props::LineSpacing::Multiple(1.));
                t.rows[r].cells[col].blocks = vec![para_block(p)];col+=1;
            }
        };
        if division {
            put(0, if self.division_sign{1}else{0}, &a);
            put(0, digits + if self.division_sign{2}else{1}, &b);
        } else {
            put(1, cols - a.chars().filter(|c|*c!=',').count(), &a);
            put(2, cols - b.chars().filter(|c|*c!=',').count(), &b);
            put(2, 0, self.operation.symbol());
        }
        if division {
            for (r, row) in t.rows.iter_mut().enumerate() {
                row.cells[digits].props.borders.as_mut().unwrap().right =
                    Some(border(1.4, Rgb(30, 49, 73)));
                if r>0 && r%2==1 {
                    for c in (if self.division_sign{1}else{0})..(if self.division_sign{digits+1}else{digits}) { row.cells[c].props.borders.as_mut().unwrap().bottom=Some(border(0.7,Rgb(105,119,139))); }
                }
                if r == 0 {
                    for c in digits + 1..cols {
                        row.cells[c].props.borders.as_mut().unwrap().bottom =
                            Some(border(1.4, Rgb(30, 49, 73)));
                    }
                }
            }
        } else {
            for cell in &mut t.rows[2].cells {
                cell.props.borders.as_mut().unwrap().bottom = Some(border(1.4, Rgb(30, 49, 73)));
            }
            for cell in &mut t.rows[0].cells {
                let p = Arc::make_mut(&mut cell.blocks[0]);
                if let Block::Para(p) = p {
                    p.mark.size = Some(11.);
                }
            }
        }
        if self.carries {
            if division {let row=carry_row(&t)?;t.rows.insert(0,row);}
            else {let row=carry_row(&t)?;t.rows[0]=row;if self.operation==Operation::Subtract{let row=carry_row(&t)?;t.rows.insert(2,row);}}
        }
        if self.dys {
            let decimals=if division{fraction_len(&a)}else{fraction_len(&a).max(fraction_len(&b))};
            for row in &mut t.rows {for(col,cell)in row.cells.iter_mut().enumerate(){
                if col==0&&!division||division&&col==digits{continue;}
                let end=if division&&col<=digits{digits+usize::from(self.division_sign)}else{cols};
                let units=end.saturating_sub(1+decimals);let distance=units.abs_diff(col);
                let color=[Rgb(25,82,174),Rgb(171,43,69),Rgb(0,112,73)][distance%3];
                cell.props.shading=Some(Rgb(240+(color.0 as u16*15/255)as u8,240+(color.1 as u16*15/255)as u8,240+(color.2 as u16*15/255)as u8));
                if let Some(b)=&mut cell.props.borders{for side in [&mut b.left,&mut b.right]{if side.as_ref().is_none_or(|b|b.width<=0.7){*side=Some(border(0.8,color));}}}
                for block in &mut cell.blocks{if let Block::Para(p)=Arc::make_mut(block){p.mark.color=Some(wordcraft_doc::props::TextColor::Rgb(color));for run in &mut p.runs{run.props.color=Some(wordcraft_doc::props::TextColor::Rgb(color));}}}
            }}
        }
        if division {
            let first=usize::from(self.carries);
            for(r,row)in t.rows.iter_mut().enumerate().skip(first){
                row.cells[digits].props.borders.as_mut().unwrap().right=Some(border(1.4,Rgb(30,49,73)));
                row.cells[digits+1].props.borders.as_mut().unwrap().left=Some(border(1.4,Rgb(30,49,73)));
                if r==first{for col in digits+1..cols{row.cells[col].props.borders.as_mut().unwrap().bottom=Some(border(1.4,Rgb(30,49,73)));}}
            }
            if let Some(next)=t.rows.get_mut(first+1){for cell in next.cells.iter_mut().skip(digits+1){cell.props.borders.as_mut().unwrap().top=Some(border(1.4,Rgb(30,49,73)));}}
        }
        Ok(t)
    }
}
pub fn selected(s: &Session) -> Option<Path> {
    let mut p = s.sel.focus.path.0.clone();
    while p.len() >= 4 {
        p.truncate(p.len() - 3);
        let path = Path(p.clone());
        if s.doc.table(s.sel.focus.story, &path).is_some_and(|t| {
            t.props
                .description
                .as_deref()
                .is_some_and(|s| s.starts_with(DESIGN))
        }) {
            return Some(path);
        }
    }
    None
}
/// Insert a real editable table. Existing text and filled operations are preserved.
pub fn apply(s: &mut Session, c: &Calculation) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let table = c.table()?;
    let snapshot = s.edit_snapshot();
    s.checkpoint("Insérer une opération à compléter");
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
        let table_cols = table.cols();
        let index = at.path.last();
        let container = s
            .doc
            .container_mut(at.story, &at.path)
            .map_err(|e| e.to_string())?;
        container.insert(index, Arc::new(Block::Table(table)));
        let offset=usize::from(c.carries&&c.operation==Operation::Divide);
        let sub=usize::from(c.carries&&c.operation==Operation::Subtract);
        let (row,col)=if c.operation==Operation::Divide{
            if c.a.is_empty(){(offset,if c.division_sign{1}else{0})}else if c.b.is_empty(){(offset,table_cols/2+1)}else{(offset+1,table_cols/2+1)}
        }else if c.a.is_empty(){(1,1)}else if c.b.is_empty(){(2+sub,1)}else{(3+sub,1)};
        let mut path = at.path.0.clone();
        path.extend([row as u32, col as u32, 0]);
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
        s.restore(snapshot);
    }
    result
}
pub const CARRY_STYLE:&str="EcrCarry";
pub fn carry_row(t:&Table)->Result<wordcraft_doc::table::Row,String>{
    let mut row=t.rows.first().cloned().ok_or("Tableau vide")?;
    row.props.height=Some(20.);row.props.height_rule=HeightRule::AtLeast;
    for cell in &mut row.cells{
        let mut p=crate::core::text("",11.,false,Rgb(30,49,73));p.props.style=Some(CARRY_STYLE.into());p.props.align=Some(Align::Center);p.props.space_after=Some(0.);p.props.space_before=Some(0.);p.mark.no_proof=Some(true);
        cell.blocks=vec![para_block(p)];cell.props.margins=Some([1.,0.,1.,0.]);cell.props.shading=Some(Rgb(246,247,249));cell.props.borders=Some(Borders::all(border(0.6,Rgb(158,168,183))));
    }Ok(row)
}
pub fn operand_row(t:&Table)->usize{
    t.rows.iter().position(|r|r.cells.iter().any(|c|c.blocks.first().and_then(|b|b.as_para()).is_none_or(|p|p.props.style.as_deref()!=Some(CARRY_STYLE)))).unwrap_or(0)
}
pub fn add_carry(s:&mut Session)->Result<(),String>{
    let g=crate::digit_grid::selected(s).ok_or("Choisis une case de l’opération.")?;
    if selected(s).is_none(){return Err("Choisis une opération posée.".into());}
    let t=s.doc.table(g.story,&g.path).ok_or("Opération absente")?;
    if t.rows.len()>=32{return Err("32 lignes maximum.".into());}
    let row=carry_row(t)?;s.checkpoint("Ajouter une ligne de retenues");
    s.doc.table_mut(g.story,&g.path).map_err(|e|e.to_string())?.rows.insert(g.row,row);
    s.sel=Selection::caret(Pos{story:g.story,path:{let mut p=g.path.0;p.extend([g.row as u32,g.col as u32,0]);Path(p)},off:0});s.touch();s.relayout();Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn all_text(t: &Table) -> String {
        t.rows
            .iter()
            .flat_map(|r| &r.cells)
            .flat_map(|c| &c.blocks)
            .filter_map(|b| b.as_para())
            .map(|p| p.plain_text())
            .collect::<Vec<_>>()
            .join("")
    }
    #[test]
    fn never_computes_or_populates_working_rows() {
        for operation in Operation::ALL {
            let c = Calculation {
                operation,
                a: "125,4".into(),
                b: "37,85".into(),
                ..Default::default()
            };
            let t = c.table().unwrap();
            let from = if operation == Operation::Divide { 1 } else { 3 };
            for r in &t.rows[from..] {
                for cell in &r.cells {
                    assert!(cell.blocks[0].as_para().unwrap().plain_text().is_empty());
                }
            }
            assert!(!all_text(&t).contains("163,25"));
        }
    }
    #[test]
    fn decimal_commas_align_without_adding_zeroes() {
        let t = Calculation {
            a: "125,4".into(),
            b: "37,85".into(),
            ..Default::default()
        }
        .table()
        .unwrap();
        let comma = |r: usize| {
            t.rows[r]
                .cells
                .iter()
                .position(|c| c.blocks[0].as_para().unwrap().plain_text().contains(','))
                .unwrap()
        };
        assert_eq!(comma(1), comma(2));
        assert_eq!(
            t.rows[1].cells.last().unwrap().blocks[0]
                .as_para()
                .unwrap()
                .plain_text(),
            " "
        );
    }
    #[test]
    fn blank_templates_are_permitted_but_zero_divisors_are_rejected() {
        for operation in Operation::ALL {
            let c = Calculation {
                operation,
                ..Default::default()
            };
            assert!(c.table().is_ok());
        }
        let mut c = Calculation {
            operation: Operation::Divide,
            a: "12,5".into(),
            ..Default::default()
        };
        // A template with a blank divisor remains available for pupils.
        assert!(c.table().is_ok());
        for zero in ["0", "0,00", "-0", "0.0"] {
            c.b = zero.into();
            assert!(matches!(c.table(), Err(ref reason) if reason == "Le diviseur ne peut pas être zéro."));
        }
        c.a = "0".into();
        c.b = "2".into();
        assert!(c.table().is_ok());
    }
    #[test]
    fn invalid_geometry_and_text_are_rejected() {
        assert!(
            Calculation {
                columns: 0,
                ..Default::default()
            }
            .table()
            .is_err()
        );
        assert!(
            Calculation {
                a: "1,2,3".into(),
                ..Default::default()
            }
            .table()
            .is_err()
        );
    }
}

#[test]
fn keyboard_operations_preserve_decimals_and_reject_zero_divisor() {
    for (input,op) in [("12,5 + 2",Operation::Add),("12,5-2",Operation::Subtract),
        ("12,5×2",Operation::Multiply),("12,5 / 2",Operation::Divide)] {
        let mut c = Calculation { a:input.into(),..Default::default() };
        assert!(c.split_input());
        assert_eq!((c.a.as_str(),c.b.as_str(),c.operation),("12,5","2",op));
        assert!(c.table().is_ok());
    }
    let mut c = Calculation { a:"-45 : 0,00".into(),..Default::default() };
    assert!(c.split_input());
    assert!(c.validate().is_err());
}
