//! Deliberate, undoable single-character entry in our operation/conversion cells.
//! No answers, remainders or products are ever computed.
use wordcraft_doc::{Path,Pos,StoryRef,para_block,props::{Align,Rgb}};
use wordcraft_engine::{Session,Selection};
#[derive(Clone,Debug)]
pub struct Grid {pub path:Path,pub story:StoryRef,pub row:usize,pub col:usize,pub rows:usize,pub cols:usize,pub first:usize,pub divider:Option<usize>,pub sign_column:bool}
pub fn selected(s:&Session)->Option<Grid>{
 let focus=&s.sel.focus;let path=crate::arithmetic::selected(s).or_else(||crate::math_tables::selected(s).and_then(|(p,m)|matches!(m,crate::math_tables::Model::Conversion(_)).then_some(p)))?;
 let tail=&focus.path.0[path.0.len()..];if tail.len()!=3{return None;}let row=tail[0]as usize;let col=tail[1]as usize;
 let table=s.doc.table(focus.story,&path)?;let desc=table.props.description.as_deref()?;
 let arithmetic=desc.starts_with(crate::arithmetic::DESIGN);
 let config=if arithmetic{desc.strip_prefix(&format!("{}:",crate::arithmetic::DESIGN)).and_then(|x|serde_json::from_str::<crate::arithmetic::Calculation>(x).ok())}else{None};
 let division=config.as_ref().is_some_and(|m|m.operation==crate::arithmetic::Operation::Divide);let sign_column=division&&config.as_ref().is_some_and(|m|m.division_sign);
 let first=if arithmetic{0}else{let(_,crate::math_tables::Model::Conversion(c))=crate::math_tables::selected(s)? else{return None;};c.header_rows()};
 if table.rows.iter().skip(first).any(|r|r.cells.len()!=table.cols()||r.cells.iter().any(|c|c.props.span>1)){return None;}
 let cell=table.rows.get(row)?.cells.get(col)?;if cell.blocks.len()!=1||!cell.blocks[0].as_para()?.objects.is_empty(){return None;}
 (row>=first&&row<table.rows.len()&&col<table.cols()).then_some(Grid{path,story:focus.story,row,col,rows:table.rows.len(),cols:table.cols(),first,divider:division.then_some(if sign_column{table.cols()/2-1}else{table.cols()/2}),sign_column})
}
fn at(g:&Grid,r:usize,c:usize)->Pos{let mut p=g.path.0.clone();p.extend([r as u32,c as u32,0]);Pos{story:g.story,path:Path(p),off:0}}
fn compact(text:&str)->String{text.chars().filter(|c|!c.is_whitespace()).collect()}
fn digit(text:&str)->Option<char>{let t=compact(text);let mut chars=t.chars();let c=chars.next()?;if !c.is_ascii_digit(){return None;}match chars.next(){None=>Some(c),Some(',')if chars.next().is_none()=>Some(c),_=>None}}
pub fn edge_comma(old:&wordcraft_doc::Paragraph,n:char,width:f32)->wordcraft_doc::Paragraph{
 let props=if old.text.is_empty(){old.mark.clone()}else{old.props_of_char(0).clone()};let mut p=wordcraft_doc::Paragraph::with_text(&format!("\t{n}\t,"),props);p.props=old.props.clone();p.props.align=Some(Align::Left);
 // Keep the comma just inside the right edge: a tab centred exactly on the
 // border clips its ink, and can push it onto an invisible second line.
 p.props.tabs=Some(vec![wordcraft_doc::props::TabStop{pos:width/2.,align:wordcraft_doc::props::TabAlign::Center,leader:Default::default()},wordcraft_doc::props::TabStop{pos:(width-3.5).max(width*0.7),align:wordcraft_doc::props::TabAlign::Center,leader:Default::default()}]);p
}
fn put(s:&mut Session,g:&Grid,r:usize,c:usize,text:&str)->Result<(),String>{
 let table=s.doc.table_mut(g.story,&g.path).map_err(|e|e.to_string())?;let width=table.grid.get(c).copied().unwrap_or(26.);let cell=&mut table.rows[r].cells[c];
 if cell.blocks.len()!=1||cell.blocks[0].as_para().is_none_or(|p|!p.objects.is_empty()){return Err("Choisis une case de chiffre simple.".into());}
 let old=cell.blocks[0].as_para().unwrap();let props=if old.text.is_empty(){old.mark.clone()}else{old.props_of_char(0).clone()};
 let comma=(text.ends_with(',')&&digit(text).is_some())||(text.chars().count()==1&&digit(text).is_some()&&old.plain_text().contains(','));
 let p=if comma{edge_comma(old,digit(text).unwrap(),width)}else{let mut p=wordcraft_doc::Paragraph::with_text(text,props);p.props=old.props.clone();p.props.align=Some(Align::Center);p.props.tabs=None;p};
 cell.blocks=vec![para_block(p)];Ok(())
}
/// Repair clipped edge tabs in older grids, without changing any digits.
pub fn repair_commas(s:&mut Session)->usize{
 fn visit(blocks:&mut wordcraft_doc::Blocks,in_grid:bool)->usize{let mut n=0;for block in blocks{if let wordcraft_doc::Block::Table(t)=std::sync::Arc::make_mut(block){let desc=t.props.description.as_deref().unwrap_or("");let grid=in_grid||desc.starts_with(crate::arithmetic::DESIGN)||(desc.starts_with("ecrinator-math-table-v1:")&&desc.contains("\"Conversion\""));if grid{for row in &mut t.rows{for(c,cell)in row.cells.iter_mut().enumerate(){let w=t.grid.get(c).copied().unwrap_or(26.);for block in &mut cell.blocks{if let wordcraft_doc::Block::Para(p)=std::sync::Arc::make_mut(block){let text=p.plain_text();if text.ends_with(',')&&p.props.tabs.as_ref().and_then(|v|v.last()).is_some_and(|tab|tab.pos>=w-0.5){if let Some(d)=digit(&text){*p=edge_comma(p,d,w);n+=1;}}}}}}}for row in &mut t.rows{for cell in &mut row.cells{n+=visit(&mut cell.blocks,grid);}}}}n}
 let mut doc=s.doc.clone();let n=visit(&mut doc.body,false);if n>0{s.checkpoint("Rendre les virgules visibles");s.doc=doc;s.touch();s.relayout();}n
}
fn comma(s:&mut Session,g:&Grid,r:usize,c:usize)->Result<(usize,usize),String>{
 let table=s.doc.table(g.story,&g.path).unwrap();let current=table.rows[r].cells[c].blocks[0].as_para().unwrap().plain_text();
 let target=if digit(&current).is_some()&&s.sel.focus.off>0{(r,c)}else{step(g,r,c,false).filter(|(row,_)|*row==r).ok_or("Ecris un chiffre avant la virgule.")?};
 let text=table.rows[target.0].cells[target.1].blocks[0].as_para().unwrap().plain_text();let n=digit(&text).ok_or("Place la virgule juste apres un chiffre.")?;
 if compact(&current)==","{
  let end=if let Some(d)=g.divider{if c<=d{d+1}else{g.cols}}else{g.cols};
  let row=&mut s.doc.table_mut(g.story,&g.path).map_err(|e|e.to_string())?.rows[r];for col in c..end.saturating_sub(1){row.cells[col].blocks=row.cells[col+1].blocks.clone();}put(s,g,r,end-1,"")?;
 }
 put(s,g,target.0,target.1,&format!("{n},"))?;Ok(if target==(r,c){step(g,r,c,true).unwrap_or((r,c))}else{(r,c)})
}

fn step(g:&Grid,r:usize,c:usize,forward:bool)->Option<(usize,usize)>{let mut n=r*g.cols+c;loop{if forward{n+=1;if n>=g.rows*g.cols{return None;}}else{if n<=g.first*g.cols{return None;}n-=1;}let rc=(n/g.cols,n%g.cols);if (g.sign_column||Some(rc.1)!=g.divider)&&!(g.sign_column&&forward&&(rc.1==0||Some(rc.1)==g.divider.map(|d|d+1))){return Some(rc);}}}
pub fn enter(s:&mut Session,text:&str)->Result<(),String>{
 let g=selected(s).ok_or("Choisis une case a remplir.")?;
 if s.sel.anchor.path!=s.sel.focus.path{return Err("Clique dans une seule case pour ecrire les chiffres.".into());}
 if needs_spread(s){return Err("Cette case contient plusieurs chiffres : clique sur Repartir.".into());}
 let chars=text.chars().filter(|c|!c.is_whitespace()).map(|c|if c=='.'{','}else if c=='-'{'−'}else{c}).collect::<Vec<_>>();if chars.is_empty(){return Ok(());}
 let arithmetic=crate::arithmetic::selected(s).is_some();
 if chars.iter().any(|c|!c.is_ascii_digit()&&!matches!(c,','|'−'|'+')&&!(arithmetic&&matches!(c,'×'|'÷'|'*'|'/'))){return Err("Un chiffre ou un signe par case, sans calcul automatique.".into());}
 let snapshot=s.edit_snapshot();s.checkpoint("Ecrire les chiffres case par case");
 let result=(||{
  let(mut r,mut c)=(g.row,g.col);let mut previous:Option<(usize,usize)>=None;
  if !g.sign_column&&Some(c)==g.divider{return Err("La separation de la division reste vide.".into());}
  for(i,ch)in chars.iter().enumerate(){
   if *ch==','{if let Some((row,col))=previous{let p=s.doc.table(g.story,&g.path).unwrap().rows[row].cells[col].blocks[0].as_para().unwrap();let n=digit(&p.plain_text()).ok_or("La virgule doit suivre un chiffre.")?;put(s,&g,row,col,&format!("{n},"))?;}else{(r,c)=comma(s,&g,r,c)?;}continue;}
   put(s,&g,r,c,&ch.to_string())?;previous=Some((r,c));
   if let Some(next)=step(&g,r,c,true){(r,c)=next;}else if chars[i+1..].iter().any(|c|*c!=','){return Err("Il manque des cases : ajoute une ligne avant de coller ce nombre.".into());}
  }
  let mut pos=at(&g,r,c);if step(&g,r,c,true).is_none(){pos.off=s.doc.table(g.story,&g.path).unwrap().rows[r].cells[c].blocks[0].as_para().unwrap().text.len();}
  s.sel=Selection::caret(pos);s.touch();s.relayout();Ok(())
 })();if result.is_err(){s.restore(snapshot);}result
}

pub fn navigate(s:&mut Session,dx:isize,dy:isize){if let Some(g)=selected(s){let row=(g.row as isize+dy).clamp(g.first as isize,g.rows as isize-1)as usize;let col=(g.col as isize+dx).clamp(0,g.cols as isize-1)as usize;let col=if !g.sign_column&&Some(col)==g.divider{if dx<0{col.saturating_sub(1)}else{(col+1).min(g.cols-1)}}else{col};s.sel=Selection::caret(at(&g,row,col));}}
pub fn erase(s:&mut Session,back:bool)->Result<(),String>{let g=selected(s).ok_or("Choisis une case.")?;let empty=s.doc.table(g.story,&g.path).unwrap().rows[g.row].cells[g.col].blocks[0].as_para().is_some_and(|p|p.plain_text().trim().is_empty());let(r,c)=if back&&empty{step(&g,g.row,g.col,false).unwrap_or((g.row,g.col))}else{(g.row,g.col)};s.checkpoint("Effacer une case");put(s,&g,r,c,"")?;s.sel=Selection::caret(at(&g,r,c));s.touch();s.relayout();Ok(())}
pub fn lower(s:&mut Session)->Result<(),String>{let g=selected(s).ok_or("Choisis une case de la division.")?;let divider=g.divider.ok_or("Cette flèche sert à abaisser un chiffre de division.")?;if (g.sign_column&&(g.col==0||g.col>divider))||(!g.sign_column&&g.col>=divider){return Err("Choisis une case à gauche de la potence.".into());}let table=s.doc.table(g.story,&g.path).unwrap();let source_row=crate::arithmetic::operand_row(table);if g.row<source_row{return Err("Choisis une case du nombre, pas une retenue.".into());}let source=table.rows[source_row].cells[g.col].blocks[0].as_para().ok_or("Chiffre absent")?.plain_text();let text=digit(&source).ok_or("La case du nombre a diviser doit contenir un chiffre.")?.to_string();let row=if g.row==source_row{(source_row+2..g.rows).find(|&r|table.rows[r].cells[g.col].blocks[0].as_para().is_some_and(|p|p.plain_text().trim().is_empty())).ok_or("Ajoute une ligne pour abaisser ce chiffre.")?}else{g.row};if !table.rows[row].cells[g.col].blocks[0].as_para().is_some_and(|p|p.plain_text().trim().is_empty()){return Err("La case d’arrivée doit être vide.".into());}s.checkpoint("Abaisser le chiffre choisi");put(s,&g,row,g.col,&text)?;s.sel=Selection::caret(at(&g,row,(g.col+1).min(if g.sign_column{divider}else{divider-1})));s.touch();s.relayout();Ok(())}
pub fn rule(s:&mut Session)->Result<(),String>{let g=selected(s).ok_or("Choisis la ligne de soustraction.")?;if crate::arithmetic::selected(s).is_none(){return Err("Choisis une opération posée.".into());}s.checkpoint("Tracer la ligne de soustraction");let table=s.doc.table_mut(g.story,&g.path).map_err(|e|e.to_string())?;let range=if let Some(d)=g.divider{if g.col>d{if g.sign_column{d+2..g.cols}else{d+1..g.cols}}else{if g.sign_column{1..d+1}else{0..d}}}else{0..g.cols};for c in range{let b=table.rows[g.row].cells[c].props.borders.get_or_insert(Default::default());b.bottom=Some(wordcraft_doc::props::Border{color:Some(Rgb(30,49,73)),..wordcraft_doc::props::Border::single(1.2)});}s.touch();s.relayout();Ok(())}

pub fn add_row(s:&mut Session)->Result<(),String>{let g=selected(s).ok_or("Choisis une opération posée.")?;if crate::arithmetic::selected(s).is_none(){return Err("Choisis une opération posée.".into());}let table=s.doc.table(g.story,&g.path).unwrap();if table.rows.len()>=32{return Err("32 lignes maximum.".into());}let mut row=table.rows.last().cloned().ok_or("Ligne absente")?;for cell in &mut row.cells{let old=cell.blocks[0].as_para().ok_or("Case non textuelle")?;let mut p=wordcraft_doc::Paragraph::with_text("",old.mark.clone());p.props=old.props.clone();cell.blocks=vec![para_block(p)];if let Some(b)=&mut cell.props.borders{b.bottom=Some(wordcraft_doc::props::Border{color:Some(Rgb(219,230,243)),..wordcraft_doc::props::Border::single(0.4)});}}if let Some(d)=g.divider{if g.rows%2==1{for cell in row.cells.iter_mut().take(if g.sign_column{d+1}else{d}).skip(if g.sign_column{1}else{0}){cell.props.borders.get_or_insert(Default::default()).bottom=Some(wordcraft_doc::props::Border{color:Some(Rgb(105,119,139)),..wordcraft_doc::props::Border::single(0.7)});}}}s.checkpoint("Ajouter une ligne à l’opération");s.doc.table_mut(g.story,&g.path).map_err(|e|e.to_string())?.rows.push(row);s.sel=Selection::caret(at(&g,g.rows,g.col));s.touch();s.relayout();Ok(())}

pub fn needs_spread(s:&Session)->bool{selected(s).is_some_and(|g|{let text=s.doc.table(g.story,&g.path).unwrap().rows[g.row].cells[g.col].blocks[0].as_para().unwrap().plain_text();compact(&text).chars().count()>1&&digit(&text).is_none()})}
pub fn spread(s:&mut Session)->Result<(),String>{
 let g=selected(s).ok_or("Choisis la case a repartir.")?;let text=s.doc.table(g.story,&g.path).unwrap().rows[g.row].cells[g.col].blocks[0].as_para().unwrap().plain_text();let chars=compact(&text).chars().collect::<Vec<_>>();if chars.len()<2||digit(&text).is_some(){return Ok(());}
 if chars.iter().any(|c|!c.is_ascii_digit()&&!matches!(c,','|'.'|'-'|'−'|'+'))||chars.iter().filter(|c|matches!(c,','|'.')).count()>1{return Err("La case ne contient pas un nombre simple.".into());}
 let count=chars.iter().filter(|c|!matches!(c,','|'.')).count();let mut positions=vec![(g.row,g.col)];for _ in 1..count{let(r,c)=*positions.last().unwrap();let next=step(&g,r,c,true).ok_or("Il manque des cases.")?;let cell=&s.doc.table(g.story,&g.path).unwrap().rows[next.0].cells[next.1];if cell.blocks.len()!=1||!cell.blocks[0].as_para().is_some_and(|p|p.objects.is_empty()&&p.plain_text().trim().is_empty()){return Err("Une case voisine est deja remplie. Elle ne sera pas ecrasee.".into());}positions.push(next);}
 let snapshot=s.edit_snapshot();s.checkpoint("Repartir les anciens chiffres");let result=(||{put(s,&g,g.row,g.col,"")?;let mut next=0;for ch in chars{if matches!(ch,','|'.'){if next==0{return Err("Ecris un chiffre avant la virgule.".into());}let(r,c)=positions[next-1];let value=s.doc.table(g.story,&g.path).unwrap().rows[r].cells[c].blocks[0].as_para().unwrap().plain_text();let n=digit(&value).ok_or("La virgule doit suivre un chiffre.")?;put(s,&g,r,c,&format!("{n},"))?;}else{let(r,c)=positions[next];put(s,&g,r,c,&ch.to_string())?;next+=1;}}
 let(r,c)=*positions.last().unwrap();let(r,c)=step(&g,r,c,true).unwrap_or((r,c));s.sel=Selection::caret(at(&g,r,c));s.touch();s.relayout();Ok(())})();if result.is_err(){s.restore(snapshot);}result
}
