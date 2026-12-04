//! Standard ODF text frames keep moved tables editable and at page coordinates.
use std::{io::{Cursor,Read,Write},sync::Arc};
use wordcraft_doc::{Block,Document,Table,StoryRef,para::Anchor};
use zip::{ZipArchive,ZipWriter,CompressionMethod,write::SimpleFileOptions};
fn order<'a>(blocks:&'a[Arc<Block>],out:&mut Vec<&'a Table>){for b in blocks{if let Some(t)=b.as_table(){out.push(t);for row in &t.rows{for cell in &row.cells{order(&cell.blocks,out);}}}}}
pub fn polish(raw:&[u8],doc:&Document)->Result<Vec<u8>,String>{
 let mut tables=Vec::new();order(&doc.body,&mut tables);
 if !doc.body.iter().any(|b|b.as_table().is_some_and(|t|t.props.float.is_some())){return Ok(raw.to_vec());}
 let mut s=wordcraft_engine::Session::new(doc.clone());let layout=s.layout();let mut frames=Vec::new();
 for(index,block)in doc.body.iter().enumerate(){let Some(t)=block.as_table()else{continue;};let Some(f)=t.props.float else{continue;};if t.props.caption.as_deref()==Some(crate::core::HEADER)||f.h_rel!=Anchor::Page||f.v_rel!=Anchor::Page{continue;}
 let number=tables.iter().position(|v|std::ptr::eq(*v,t)).ok_or("Tableau exporté introuvable")?+1;
 let placement=layout.pages.iter().enumerate().find_map(|(page,pg)|{let mut bounds:Option<(f32,f32,f32,f32)>=None;for item in &pg.items{if let wordcraft_engine::layout::Placed::Cell{story,table,rect,..}=item{if *story==StoryRef::Body&&table.0==[index as u32]{bounds=Some(bounds.map_or((rect.x,rect.y,rect.x+rect.w,rect.y+rect.h),|(x,y,r,b)|(x.min(rect.x),y.min(rect.y),r.max(rect.x+rect.w),b.max(rect.y+rect.h))));}}}bounds.map(|b|(page,b))});
 if let Some((page,(x,y,r,b)))=placement{frames.push((number,page,x,y,r-x,b-y));}
 }
 let mut input=ZipArchive::new(Cursor::new(raw)).map_err(|e|e.to_string())?;let mut out=ZipWriter::new(Cursor::new(Vec::new()));
 for i in 0..input.len(){let mut file=input.by_index(i).map_err(|e|e.to_string())?;let name=file.name().to_owned();let mut data=Vec::new();file.read_to_end(&mut data).map_err(|e|e.to_string())?;
 if name=="content.xml"{let mut xml=String::from_utf8(data).map_err(|e|e.to_string())?;let mut styles=String::new();
 for(n,page,x,y,w,h)in &frames{let marker=format!("table:name=\"Table{n}\"");let at=xml.find(&marker).ok_or("Tableau absent du contenu ODT")?;let start=xml[..at].rfind("<table:table ").ok_or("Début de tableau ODT introuvable")?;
 let(mut scan,mut depth)=(start+1,1usize);let end=loop{let open=xml[scan..].find("<table:table ").map(|v|scan+v);let close=xml[scan..].find("</table:table>").map(|v|scan+v).ok_or("Tableau ODT incomplet")?;if open.is_some_and(|v|v<close){scan=open.unwrap_or(close)+1;depth+=1;}else{depth-=1;scan=close+14;if depth==0{break scan;}}};
 let table=&xml[start..end];let wrapped=format!(r#"<text:p><draw:frame draw:name="Écrinator.Table{n}" draw:style-name="EcrFloatTable{n}" text:anchor-type="page" text:anchor-page-number="{}" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" ><draw:text-box fo:min-height="{h}pt">{table}</draw:text-box></draw:frame></text:p>"#,page+1);
 xml.replace_range(start..end,&wrapped);
 styles.push_str(&format!(r#"<style:style style:name="EcrFloatTable{n}" style:family="graphic" style:parent-style-name="Frame"><style:graphic-properties draw:fill="none" draw:stroke="none" draw:auto-grow-height="true" style:wrap="parallel" style:horizontal-pos="from-left" style:horizontal-rel="page" style:vertical-pos="from-top" style:vertical-rel="page" fo:padding="0pt" fo:border="none" fo:margin="0pt"/></style:style>"#));
 }
 data=xml.replace("</office:automatic-styles>",&format!("{styles}</office:automatic-styles>")).into_bytes();
 }
 out.start_file(&name,SimpleFileOptions::default().compression_method(if name=="mimetype"{CompressionMethod::Stored}else{CompressionMethod::Deflated})).map_err(|e|e.to_string())?;out.write_all(&data).map_err(|e|e.to_string())?;
 }Ok(out.finish().map_err(|e|e.to_string())?.into_inner())
}
