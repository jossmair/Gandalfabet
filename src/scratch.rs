//! Offline educational illustrations rendered from upstream scratchblocks 3.7.1.
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};
use wordcraft_doc::{InlineObject, Pos};
use wordcraft_engine::{Selection, Session};
#[derive(Deserialize)]
pub struct Template {
    pub title: String,
    pub code: String,
    pub svg: String,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub fields: Vec<[f32;4]>,
}
pub fn catalogue() -> &'static [Template] {
    static DATA: OnceLock<Vec<Template>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/scratch/catalogue.json"))
            .expect("Scratch assets")
    })
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Piece {
    pub template: usize,
    pub values: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Script {
    pub pieces: Vec<Piece>,
    pub width_cm: f32,
    #[serde(default)]
    pub positions: Vec<[f32;2]>,
}
impl Default for Script {
    fn default() -> Self {
        Self {
            pieces: vec![Piece::new(0), Piece::new(1)],
            width_cm: 12.,
            positions: vec![],
        }
    }
}
fn literals(svg:&str)->Vec<(usize,usize)>{
    let mut result=Vec::new();let mut at=0;
    while let Some(p)=svg[at..].find("<text"){let p=at+p;let Some(end_tag)=svg[p..].find('>')else{break;};let start=p+end_tag+1;let Some(end)=svg[start..].find("</text>")else{break;};let end=start+end;if svg[p..start].contains("sb3-literal-")&&!svg[start..end].contains('<'){result.push((start,end));}at=end+7;}result
}
impl Piece {
    pub fn new(template: usize) -> Self {
        let svg = &catalogue()[template].svg;
        Self {
            template,
            values: literals(svg)
                .iter()
                .map(|&(a, b)| svg[a..b].to_string())
                .collect(),
        }
    }
    pub fn value_limit(&self, index: usize) -> usize {
        let svg = &catalogue()[self.template].svg;
        literals(svg)
            .get(index)
            .map(|&(a, b)| svg[a..b].chars().count().max(4))
            .unwrap_or(3)
    }
    pub fn title(&self) -> &str {
        catalogue()
            .get(self.template)
            .map(|t| t.title.as_str())
            .unwrap_or("Bloc invalide")
    }
    pub fn svg(&self) -> Result<String, String> {
        let t = catalogue()
            .get(self.template)
            .ok_or("Bloc Scratch inconnu")?;
        let ranges = literals(&t.svg);
        if ranges.len() != self.values.len() {
            return Err("Champs Scratch invalides".into());
        }
        let mut svg = t.svg.clone();
        for ((index, (a, b)), v) in ranges.into_iter().enumerate().zip(&self.values).rev() {
            if v.chars().count() > t.svg[a..b].chars().count().max(4) {
                return Err("Cette valeur dépasse la place disponible dans le bloc.".into());
            }
            let escaped = v
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            svg.replace_range(a..b, &escaped);
            if let Some(field)=t.fields.get(index){
                if let Some(start)=svg[..a].rfind("<text") {let mut tag=svg[start..a].to_string();
                    if let Some(at)=tag.find("translate("){if let Some(end)=tag[at..].find(')'){let pair=tag[at+10..at+end].split_whitespace().collect::<Vec<_>>();if pair.len()==2{let y=pair[1].to_string();tag.replace_range(at..at+end+1,&format!("translate({} {y})",field[2]/2.));let size=(16f32).min((field[2]-10.)/(v.chars().count().max(1)as f32*0.6)).max(10.);tag=tag.replace('>',&format!(" text-anchor=\"middle\" style=\"font-size:{size}px\">"));svg.replace_range(start..a,&tag);}}}
                }
            }
        }
        Ok(svg)
    }
}
impl Script {
    /// Resolve a drop before painting it: connector overlap is allowed, bodies never overlap.
    pub fn landing(&self,index:Option<usize>,template:usize,pos:[f32;2])->Result<[f32;2],String>{
        let t=catalogue().get(template).ok_or("Bloc inconnu")?;
        if pos.iter().any(|v|!v.is_finite()||*v<0.||*v>4000.){return Err("Position du bloc invalide".into());}
        let layout=self.layout();let mut result=pos;let mut nearest=40f32;
        for(j,p)in self.pieces.iter().enumerate(){if Some(j)==index{continue;}let q=layout[j];let other=&catalogue()[p.template];
            for y in [q[1]+other.height-7.,q[1]-t.height+7.] {if y<0.{continue;}let distance=((pos[0]-q[0]).powi(2)+(pos[1]-y).powi(2)).sqrt();if (pos[0]-q[0]).abs()<=18. && (pos[1]-y).abs()<=28. && distance<nearest{nearest=distance;result=[q[0],y];}}
        }
        for _ in 0..=self.pieces.len(){
            let mut obstruction=None;
            for(j,p)in self.pieces.iter().enumerate(){if Some(j)==index{continue;}let q=layout[j];let other=&catalogue()[p.template];
                if result[0]<q[0]+other.width && result[0]+t.width>q[0] && result[1]<q[1]+other.height-7.-0.01 && result[1]+t.height-7.>q[1]+0.01 {obstruction=Some([result[0],q[1]+other.height+10.]);break;}
            }
            if let Some(p)=obstruction{result=p;}else{return Ok(result);}
        }
        Err("Dépose le bloc dans un espace libre.".into())
    }
    pub fn layout(&self)->Vec<[f32;2]>{let mut layout=if self.positions.len()==self.pieces.len()&&!self.positions.is_empty(){self.positions.clone()}else{let mut y=0.;self.pieces.iter().map(|p|{let pos=[0.,y];y+=catalogue().get(p.template).map(|t|t.height-7.).unwrap_or(0.);pos}).collect::<Vec<_>>()};if self.pieces.len()>1&&self.pieces[0].template==0{let left=layout.iter().skip(1).map(|v|v[0]).fold(f32::INFINITY,f32::min);let right=layout.iter().zip(&self.pieces).skip(1).map(|(v,p)|v[0]+catalogue()[p.template].width).fold(0f32,f32::max);layout[0][0]=(left+(right-left-catalogue()[0].width)/2.).max(0.);}layout}
    pub fn ensure_layout(&mut self){self.positions=self.layout();}
    pub fn place(&mut self,index:Option<usize>,template:usize,pos:[f32;2])->Result<(),String>{let mut draft=self.clone();draft.ensure_layout();let pos=draft.landing(index,template,pos)?;if let Some(i)=index{let at=draft.positions.get_mut(i).ok_or("Bloc absent")?;*at=pos;}else{if draft.pieces.len()>=20{return Err("20 blocs maximum par illustration.".into());}draft.pieces.push(Piece::new(template));draft.positions.push(pos);}draft.svg()?;*self=draft;Ok(())}
    pub fn remove(&mut self,i:usize){if i<self.pieces.len(){self.ensure_layout();self.pieces.remove(i);self.positions.remove(i);}}
    pub fn svg(&self) -> Result<(String, f32, f32), String> {
        if self.pieces.is_empty()
            || self.pieces.len() > 20
            || !self.width_cm.is_finite()
            || !(3. ..=16.).contains(&self.width_cm)
        {
            return Err("Choisis entre 1 et 20 blocs et une largeur de 3 à 16 cm.".into());
        }
        if !self.positions.is_empty()&&(self.positions.len()!=self.pieces.len()||self.positions.iter().flatten().any(|v|!v.is_finite()||*v<0.||*v>4000.)){return Err("Positions des blocs invalides".into());}
        let layout=self.layout();let mut w=0f32;let mut h=0f32;let mut pieces=Vec::new();
        for (i,p)in self.pieces.iter().enumerate(){let svg=p.svg()?;let t=&catalogue()[p.template];let[x,y]=layout[i];w=w.max(x+t.width);h=h.max(y+t.height);pieces.push((svg,x,y));}
        let min_x=layout.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min);
        let min_y=layout.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
        w-=min_x;h=h-min_y+7.;
        for (_,x,y) in &mut pieces{*x-=min_x;*y-=min_y;}
        if h > 4000. || w * h * 9. > 16000000. {
            return Err("Ce groupe de blocs est trop grand.".into());
        }
        let mut out = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
        );
        for (svg, x, y) in pieces {
            out.push_str(&format!("<g transform=\"translate({x} {y})\">{svg}</g>"));
        }
        out.push_str("</svg>");
        Ok((out, w, h))
    }
    pub fn png(&self) -> Result<(Vec<u8>, f32, f32), String> {
        let (svg, w, h) = self.svg()?;
        let mut opt = resvg::usvg::Options::default();
        let fonts = opt.fontdb_mut();
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
        for name in ["arial.ttf", "arialbd.ttf"] {
            if let Ok(data) = std::fs::read(std::path::Path::new(&windir).join("Fonts").join(name))
            {
                fonts.load_font_data(data);
            }
        }
        let tree = resvg::usvg::Tree::from_str(&svg, &opt).map_err(|e| e.to_string())?;
        let scale = 3.;
        let mut pix =
            resvg::tiny_skia::Pixmap::new((w * scale).ceil() as u32, (h * scale).ceil() as u32)
                .ok_or("Dessin Scratch trop grand")?;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pix.as_mut(),
        );
        Ok((pix.encode_png().map_err(|e| e.to_string())?, w, h))
    }
}
const PREFIX: &str = "Écrinator.Scratch.v1:";
pub fn resize(s:&mut Session,width_cm:f32)->Result<(),String>{
    let(pos,mut model)=selected(s).ok_or("Sélectionne les blocs à redimensionner.")?;
    if !width_cm.is_finite()||!(3. ..=16.).contains(&width_cm){return Err("Largeur : de 3 à 16 cm.".into());}
    model.width_cm=width_cm;let(_,gw,gh)=model.svg()?;let width=width_cm*72./2.54;let height=width*gh/gw;
    if height>650.{return Err("Ces blocs seraient trop hauts pour la page.".into());}
    let alt=format!("{PREFIX}{}",serde_json::to_string(&model).map_err(|e|e.to_string())?);
    let page=s.doc.sections().first().map(|(_,p)|(p.page_w,p.page_h)).unwrap_or((595.276,841.89));
    let snapshot=s.edit_snapshot();s.checkpoint("Redimensionner les blocs");
    let result=(||{let p=s.doc.para_mut(pos.story,&pos.path).map_err(|e|e.to_string())?;
        match p.object_at_mut(pos.off).ok_or("Blocs introuvables")? {
            InlineObject::Image{w,h,alt:a,float,..}|InlineObject::Graphic{w,h,alt:a,float,..}=>{*w=width;*h=height;*a=alt;if float.wrap!=wordcraft_doc::para::Wrap::Inline{float.x=float.x.clamp(0.,(page.0-width).max(0.));float.y=float.y.clamp(0.,(page.1-height).max(0.));}},
            _=>return Err("Objet non redimensionnable".into()),
        }p.touch();s.touch();s.relayout();Ok(())})();
    if result.is_err(){s.restore(snapshot);}result
}
pub fn selected(s: &Session) -> Option<(Pos, Script)> {
    for p in [&s.sel.anchor, &s.sel.focus] {
        for off in [Some(p.off), p.off.checked_sub('\u{fffc}'.len_utf8())]
            .into_iter()
            .flatten()
        {
            let at = Pos { off, ..p.clone() };
            if let Some(InlineObject::Image { alt, .. } | InlineObject::Graphic { alt, .. }) =
                s.doc.para_at(&at).and_then(|p| p.object_at(off))
            {
                if let Some(json) = alt.strip_prefix(PREFIX) {
                    if json.len() < 32000 {
                        if let Ok(mut script) = serde_json::from_str::<Script>(json) {
                            for piece in &mut script.pieces{if piece.template<catalogue().len(){let defaults=Piece::new(piece.template).values;if piece.values.len()+1==defaults.len(){piece.values.insert(0,defaults[0].clone());}}}
                            if script.svg().is_ok() {
                                return Some((at, script));
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
pub fn apply(s: &mut Session, script: &Script) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let (_, w, h) = script.svg()?;
    let width = script.width_cm * 72. / 2.54;
    let height = width * h / w;
    if height > 650. {
        return Err("Le programme est trop haut : insère-le en plusieurs groupes.".into());
    }
    let (data, _, _) = script.png()?;
    let snapshot = s.edit_snapshot();
    s.checkpoint("Insérer les blocs Scratch");
    let result = (|| {
        use sha2::{Digest, Sha256};
        let key = format!(
            "ecr-scratch-{}.png",
            Sha256::digest(&data)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        s.doc.media.insert(key.clone(), Arc::new(data));
        crate::image_credits::store(
            &mut s.doc,
            &crate::image_credits::Credit {
                title: "Blocs Scratch 3".into(),
                author: "Tim Radvan, contributeurs scratchblocks ; icônes Scratch Blocks".into(),
                license: "MIT (scratchblocks), Apache-2.0 (icônes)".into(),
                license_url: "https://github.com/scratchblocks/scratchblocks/blob/main/LICENSE"
                    .into(),
                source_url: "https://github.com/scratchblocks/scratchblocks".into(),
                version: "3.7.1".into(),
                changes: "Libellés français et assemblage dans Écrinator".into(),
                proof_url: "https://github.com/scratchblocks/scratchblocks#credits".into(),
                sha256: key
                    .trim_start_matches("ecr-scratch-")
                    .trim_end_matches(".png")
                    .into(),
            },
        )?;
        let (svg,_,_)=script.svg()?;
        let svg_key=key.replace(".png",".svg");s.doc.media.insert(svg_key.clone(),Arc::new(svg.as_bytes().to_vec()));
        let mut graphic=crate::vector_art::from_svg(&svg)?;graphic.app_data=Some(format!("Écrinator.Blocks.svg.v1:{svg_key}"));
        let mut object=InlineObject::Graphic{w:width,h:height,alt:format!("{PREFIX}{}",serde_json::to_string(script).map_err(|e|e.to_string())?),float:Default::default(),graphic:Arc::new(graphic)};
        if let Some((at, _)) = selected(s) {
            let p = s
                .doc
                .para_mut(at.story, &at.path)
                .map_err(|e| e.to_string())?;
            let slot = p.object_at_mut(at.off).ok_or("Blocs introuvables")?;
            let old=match &*slot{InlineObject::Image{float,..}|InlineObject::Graphic{float,..}=>Some(float.clone()),_=>None};
            if let (Some(old),InlineObject::Graphic{float,..})=(old,&mut object){*float=old;}
            *slot = object;
            p.touch();
        } else {
            let (a, b) = s.sel.ordered();
            let (a, b) = (a.clone(), b.clone());
            let at = if a == b {
                a
            } else {
                s.doc.delete_range(&a, &b).map_err(|e| e.to_string())?
            };
            let end = s
                .doc
                .insert_object(&at, object, &s.typing_props())
                .map_err(|e| e.to_string())?;
            s.sel = Selection {
                anchor: at,
                focus: end,
            };
        }
        if selected(s).is_some_and(|(p,_)|p.path.0.len()>1){detach_cell(s)?;}
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(snapshot);
    }
    result
}

pub fn png_asset(index:usize)->&'static [u8]{match index{
0=>include_bytes!("../assets/scratch/png/00.png"),
1=>include_bytes!("../assets/scratch/png/01.png"),
2=>include_bytes!("../assets/scratch/png/02.png"),
3=>include_bytes!("../assets/scratch/png/03.png"),
4=>include_bytes!("../assets/scratch/png/04.png"),
5=>include_bytes!("../assets/scratch/png/05.png"),
6=>include_bytes!("../assets/scratch/png/06.png"),
7=>include_bytes!("../assets/scratch/png/07.png"),
8=>include_bytes!("../assets/scratch/png/08.png"),
9=>include_bytes!("../assets/scratch/png/09.png"),
10=>include_bytes!("../assets/scratch/png/10.png"),
11=>include_bytes!("../assets/scratch/png/11.png"),
12=>include_bytes!("../assets/scratch/png/12.png"),
13=>include_bytes!("../assets/scratch/png/13.png"),
14=>include_bytes!("../assets/scratch/png/14.png"),
15=>include_bytes!("../assets/scratch/png/15.png"),
16=>include_bytes!("../assets/scratch/png/16.png"),
17=>include_bytes!("../assets/scratch/png/17.png"),
18=>include_bytes!("../assets/scratch/png/18.png"),
19=>include_bytes!("../assets/scratch/png/19.png"),
20=>include_bytes!("../assets/scratch/png/20.png"),
21=>include_bytes!("../assets/scratch/png/21.png"),
22=>include_bytes!("../assets/scratch/png/22.png"),
23=>include_bytes!("../assets/scratch/png/23.png"),
24=>include_bytes!("../assets/scratch/png/24.png"),
25=>include_bytes!("../assets/scratch/png/25.png"),
26=>include_bytes!("../assets/scratch/png/26.png"),
_=>&[],
}}

/// Promote only the selected image out of its cell, keeping the table and its text.
fn detach_cell(s:&mut Session)->Result<Pos,String>{
    let (pos,_)=selected(s).ok_or("Sélectionne les blocs Scratch.")?;
    if pos.path.0.len()==1{return Ok(pos);}
    if pos.story!=wordcraft_doc::StoryRef::Body{return Err("Déplace les blocs dans le corps du document.".into());}
    let object=s.doc.para_at(&pos).and_then(|p|p.object_at(pos.off)).cloned().ok_or("Blocs introuvables")?;
    let end=Pos{off:pos.off+'\u{fffc}'.len_utf8(),..pos.clone()};
    s.doc.delete_range(&pos,&end).map_err(|e|e.to_string())?;
    let index=pos.path.0[0] as usize+1;
    s.doc.body.insert(index,wordcraft_doc::para_block(wordcraft_doc::Paragraph::new()));
    let at=Pos{story:pos.story,path:wordcraft_doc::Path(vec![index as u32]),off:0};
    let end=s.doc.insert_object(&at,object,&s.typing_props()).map_err(|e|e.to_string())?;
    s.sel=Selection{anchor:at.clone(),focus:end};Ok(at)
}
pub fn move_on_page(s:&mut Session,x:f32,y:f32,page:usize)->Result<(),String>{
    if !x.is_finite()||!y.is_finite(){return Err("Position invalide".into());}
    let layout=s.layout();let pg=layout.pages.get(page).ok_or("Page introuvable")?;let (pw,ph)=(pg.w,pg.h);
    let floor=if page==0 && crate::core::School::read(&s.doc).banner_visible(){s.doc.body.first().and_then(|b|b.as_table()).map(crate::core::banner_height).unwrap_or(0.)+8.}else{0.};
    let snapshot=s.edit_snapshot();s.checkpoint("Déplacer les blocs Scratch");
    let result=(||{let pos=detach_cell(s)?;let p=s.doc.para_mut(pos.story,&pos.path).map_err(|e|e.to_string())?;
        let Some(InlineObject::Image{float,w,h,..}|InlineObject::Graphic{float,w,h,..})=p.object_at_mut(pos.off)else{return Err("Blocs introuvables".into());};
        float.wrap=wordcraft_doc::para::Wrap::Square;float.h_rel=wordcraft_doc::para::Anchor::Page;float.v_rel=wordcraft_doc::para::Anchor::Page;float.h_align=None;float.v_align=None;
        float.x=x.clamp(0.,(pw-*w).max(0.));float.y=y.clamp(floor,(ph-*h).max(floor));float.dist=8.;float.dist_top=4.;float.dist_bottom=4.;p.touch();s.touch();s.relayout();Ok(())})();
    if result.is_err(){s.restore(snapshot);}result
}
pub fn delete(s:&mut Session)->Result<(),String>{
    let(pos,_)=selected(s).ok_or("Sélectionne les blocs Scratch")?;
    let end=Pos{off:pos.off+'\u{fffc}'.len_utf8(),..pos.clone()};
    let snapshot=s.edit_snapshot();s.checkpoint("Supprimer les blocs Scratch");
    match s.doc.delete_range(&pos,&end){Ok(at)=>{s.sel=Selection::caret(at);s.touch();s.relayout();Ok(())},Err(e)=>{s.restore(snapshot);Err(e.to_string())}}
}
