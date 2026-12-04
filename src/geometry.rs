//! Constrained school geometry, stored with the native vector drawing.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wordcraft_doc::{
    InlineObject, Pos,
    graphic::{Graphic, GraphicItem, GraphicKind, PathSeg, TextAlign},
    para::{Float, ShapeKind},
    props::Rgb,
};
use wordcraft_engine::{Selection, Session};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Segment,
    Circle,
    Triangle,
    RightTriangle,
    Isosceles,
    Equilateral,
    Quadrilateral,
    Rectangle,
    Square,
    Parallelogram,
    Rhombus,
}
pub const KINDS: &[(Kind, &str)] = &[
    (Kind::Segment, "Segment"),
    (Kind::Circle, "Cercle"),
    (Kind::Triangle, "Triangle libre"),
    (Kind::RightTriangle, "Triangle rectangle"),
    (Kind::Isosceles, "Triangle isocèle"),
    (Kind::Equilateral, "Triangle équilatéral"),
    (Kind::Quadrilateral, "Quadrilatère libre"),
    (Kind::Rectangle, "Rectangle"),
    (Kind::Square, "Carré"),
    (Kind::Parallelogram, "Parallélogramme"),
    (Kind::Rhombus, "Losange"),
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    pub kind: Kind,
    pub points: Vec<[f32; 2]>,
    pub names: Vec<String>,
    #[serde(default)]
    pub label_offsets: Vec<[f32;2]>,
    #[serde(default)]
    pub joins: Vec<[usize;4]>,
    pub ticks: Vec<u8>,
    pub bisectors: Vec<bool>,
    pub midpoints: Vec<bool>,
    pub right_angles: Vec<bool>,
    pub diagonals: bool,
    pub lengths: bool,
    #[serde(default)]
    pub extra: Vec<Geometry>,
    #[serde(default)]
    pub show_grid: bool,
    #[serde(default)]
    pub snap: bool,
    #[serde(default = "default_width_cm")]
    pub width_cm: f32,
    #[serde(default = "default_square_cm")]
    pub square_cm: f32,
}
fn default_width_cm() -> f32 {
    10.
}
fn default_square_cm() -> f32 {
    0.5
}
#[derive(Serialize, Deserialize)]
struct Model {
    version: u32,
    geometry: Geometry,
}
fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn mul(a: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] * k, a[1] * k]
}
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: [f32; 2]) -> f32 {
    dot(a, a).sqrt()
}
pub fn project_segment(p:[f32;2],a:[f32;2],b:[f32;2])->([f32;2],f32,f32){let v=sub(b,a);let t=(dot(sub(p,a),v)/dot(v,v).max(0.001)).clamp(0.,1.);let q=add(a,mul(v,t));(q,t,len(sub(p,q)))}
impl Default for Geometry {
    fn default() -> Self {
        Self::preset(Kind::Isosceles)
    }
}
impl Geometry {
    pub fn preset(kind: Kind) -> Self {
        let triangle = matches!(
            kind,
            Kind::Triangle | Kind::RightTriangle | Kind::Isosceles | Kind::Equilateral
        );
        let n = if matches!(kind, Kind::Segment | Kind::Circle) {
            2
        } else if triangle {
            3
        } else {
            4
        };
        let mut s = Self {
            kind,
            points: if n == 2 {
                vec![[235., 160.], [365., 160.]]
            } else if triangle {
                vec![[145., 250.], [375., 250.], [260., 65.]]
            } else {
                vec![[135., 70.], [365., 70.], [365., 245.], [135., 245.]]
            },
            names: (0..n)
                .map(|i| ((b'A' + i as u8) as char).to_string())
                .collect(),
            ticks: vec![0; n],
            bisectors: vec![false; n],
            midpoints: vec![false; n],
            right_angles: vec![false; n],
            diagonals: false,
            lengths: false,
            label_offsets: vec![],
            joins: vec![],
            extra: vec![],
            show_grid: false,
            snap: false,
            width_cm: default_width_cm(),
            square_cm: default_square_cm(),
        };
        s.constrain();
        match kind {
            Kind::Isosceles => {
                s.ticks[1] = 1;
                s.ticks[2] = 1;
            }
            Kind::Equilateral | Kind::Square | Kind::Rhombus => s.ticks.fill(1),
            Kind::Rectangle | Kind::Parallelogram => {
                s.ticks = vec![1, 2, 1, 2];
            }
            _ => {}
        }
        for i in 0..n {
            s.right_angles[i] = s.is_right(i);
        }
        s
    }
    fn constrain(&mut self) {
        if self.points.len() < 3 {
            return;
        }
        let a = self.points[0];
        let b = self.points[1];
        let v = sub(b, a);
        let w = len(v).max(1.);
        let normal = [-v[1] / w, v[0] / w];
        let c = self.points[2];
        let h = dot(sub(c, a), normal);
        match self.kind {
            Kind::RightTriangle => self.points[2] = add(a, mul(normal, h)),
            Kind::Isosceles => self.points[2] = add(mul(add(a, b), 0.5), mul(normal, h)),
            Kind::Equilateral => {
                self.points[2] = add(
                    mul(add(a, b), 0.5),
                    mul(normal, h.signum() * w * 3f32.sqrt() / 2.),
                )
            }
            Kind::Rectangle | Kind::Square => {
                let h = if self.kind == Kind::Square {
                    h.signum() * w
                } else {
                    h
                };
                self.points[2] = add(b, mul(normal, h));
                self.points[3] = add(a, mul(normal, h));
            }
            Kind::Parallelogram => self.points[3] = add(a, sub(c, b)),
            Kind::Rhombus => {
                let d = sub(c, b);
                self.points[2] = add(b, mul(d, w / len(d).max(1.)));
                self.points[3] = add(a, sub(self.points[2], b));
            }
            _ => {}
        }
    }
    pub fn move_point(&mut self, index: usize, x: f32, y: f32) -> bool {
        if index >= self.points.len() || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let mut next = self.clone();
        let p = [x.clamp(25., 495.), y.clamp(25., 295.)];
        if index == 0 && !matches!(self.kind, Kind::Triangle | Kind::Quadrilateral) {
            let delta = sub(p, self.points[0]);
            for v in &mut next.points {
                *v = add(*v, delta);
            }
        } else {
            next.points[index] = p;
            if index == 3 && !matches!(self.kind, Kind::Quadrilateral) {
                next.points[2] = add(p, sub(next.points[1], next.points[0]));
            }
            next.constrain();
        }
        for i in 0..next.points.len() {
            if !next.is_right(i) {
                next.right_angles[i] = false;
            }
        }
        if next.validate().is_err() {
            return false;
        }
        *self = next;
        true
    }
    pub fn is_right(&self, i: usize) -> bool {
        let n = self.points.len();
        if n < 3 || i >= n {
            return false;
        }
        let a = sub(self.points[(i + n - 1) % n], self.points[i]);
        let b = sub(self.points[(i + 1) % n], self.points[i]);
        dot(a, b).abs() <= len(a) * len(b) * 0.001
    }
    pub fn label_offset(&self,i:usize)->[f32;2]{self.label_offsets.get(i).copied().unwrap_or_else(||{
 if self.kind==Kind::Circle&&i==0{return [14.,-14.];}
 let n=self.points.len().max(1)as f32;let cx=self.points.iter().map(|p|p[0]).sum::<f32>()/n;let cy=self.points.iter().map(|p|p[1]).sum::<f32>()/n;let p=self.points[i];let dx=p[0]-cx;let dy=p[1]-cy;let length=dx.hypot(dy);let mut o=if length<1.{[15.,28.]}else{[dx/length*34.,15.+dy/length*30.]};if p[1]<45.{o[0]=if dx<0.{-34.}else{34.};o[1]=15.;}if p[1]>275.{o[0]=if dx<0.{-34.}else{34.};o[1]=0.;}if p[0]<35.{o[0]=34.;}if p[0]>485.{o[0]=-34.;}o
})}
    pub fn set_label_offset(&mut self,i:usize,offset:[f32;2]){let offsets=(0..self.points.len()).map(|j|self.label_offset(j)).collect();self.label_offsets=offsets;if let Some(o)=self.label_offsets.get_mut(i){*o=[offset[0].clamp(-70.,70.),offset[1].clamp(-70.,70.)];}}
    /// Rigid rotation: point coordinates carry the orientation, with no change of scale.
    pub fn rotate(&mut self,degrees:f32,pivot:[f32;2])->bool{
        if !degrees.is_finite()||pivot.iter().any(|v|!v.is_finite()){return false;}
        let mut next=self.clone();let angle=degrees.to_radians();let(c,s)=(angle.cos(),angle.sin());
        for p in &mut next.points{let v=sub(*p,pivot);*p=add(pivot,[v[0]*c-v[1]*s,v[0]*s+v[1]*c]);}
        if self.kind!=Kind::Circle&&len(sub(pivot,self.rotation_center()))<0.01{
            let minx=next.points.iter().map(|p|p[0]).fold(f32::INFINITY,f32::min);let maxx=next.points.iter().map(|p|p[0]).fold(f32::NEG_INFINITY,f32::max);
            let miny=next.points.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);let maxy=next.points.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);
            if maxx-minx>490.||maxy-miny>290.{return false;}
            let dx=if minx<15.{15.-minx}else if maxx>505.{505.-maxx}else{0.};let dy=if miny<15.{15.-miny}else if maxy>305.{305.-maxy}else{0.};
            for p in &mut next.points{p[0]+=dx;p[1]+=dy;}
        }
        if next.validate().is_err(){return false;}*self=next;true
    }
    pub fn rotation_center(&self)->[f32;2]{
        if self.kind==Kind::Circle{return self.points[0];}
        mul(self.points.iter().copied().fold([0.,0.],add),1./self.points.len()as f32)
    }
    fn align_vertex(&mut self,index:usize,p:[f32;2])->bool{
        if len(sub(self.points[index],p))<0.01{return true;}
        let mut next=self.clone();
        if next.move_point(index,p[0],p[1])&&len(sub(next.points[index],p))<0.01{*self=next;return true;}
        let delta=sub(p,self.points[index]);self.translate(delta[0],delta[1])
    }
    /// Snap and actually link a nearby vertex; independent from the grid option.
    pub fn fuse_active_nearby(&mut self,active:usize,radius:f32)->Result<usize,String>{
        if active>=self.figure_count()||!radius.is_finite()||radius<=0.{return Err("Aimantation invalide".into());}
        let mut candidates=Vec::new();
        for other in 0..self.figure_count(){if other==active{continue;}for i in 0..self.figure(active).points.len(){for j in 0..self.figure(other).points.len(){
            if self.joins.iter().any(|v|*v==[active,i,other,j]||*v==[other,j,active,i]){continue;}
            let distance=len(sub(self.figure(active).points[i],self.figure(other).points[j]));
            if distance<=radius{candidates.push((distance,i,other,j));}
        }}}
        candidates.sort_by(|a,b|a.0.total_cmp(&b.0));
        for(_,i,other,j)in candidates{
            let mut draft=self.clone();let target=draft.figure(other).points[j];let mut figure=draft.figure(active).clone();figure.extra.clear();figure.joins.clear();
            if !figure.align_vertex(i,target){continue;}draft.set_figure(active,figure);
            // Shared names must not collide with another vertex of either figure.
            let mut component=vec![(active,i),(other,j)];
            for _ in 0..draft.joins.len(){for &[a,ai,b,bi]in &draft.joins{if component.contains(&(a,ai))||component.contains(&(b,bi)){for vertex in [(a,ai),(b,bi)]{if !component.contains(&vertex){component.push(vertex);}}}}}
            let preferred=draft.figure(other).names[j].clone();
            let names=std::iter::once(preferred).chain((0..100).map(|n|if n<26{((b'A'+n as u8)as char).to_string()}else{format!("P{n}")}));
            let Some(name)=names.into_iter().find(|name|component.iter().all(|&(f,_)|draft.figure(f).names.iter().enumerate().all(|(v,n)|n!=name||component.contains(&(f,v)))))else{continue;};
            let offset=draft.figure(other).label_offset(j);
            for &(f,v)in &component{let mut g=draft.figure(f).clone();g.names[v]=name.clone();g.set_label_offset(v,offset);draft.set_figure(f,g);}
            draft.joins.push([other,j,active,i]);
            if !draft.sync_joins(active)||draft.validate().is_err(){continue;}*self=draft;return Ok(1);
        }
        Ok(0)
    }
    /// Magnetic placement on a segment, without inventing a vertex or changing a label.
    pub fn snap_active_to_segment(&mut self,active:usize,radius:f32)->Result<bool,String>{
        if active>=self.figure_count()||!radius.is_finite()||radius<=0.{return Err("Aimantation invalide".into());}
        let fixed=self.joins.iter().filter_map(|&[a,i,b,j]|if a==active{Some(i)}else if b==active{Some(j)}else{None}).collect::<std::collections::BTreeSet<_>>();
        let original=self.figure(active);let mut candidates=Vec::new();
        for other in 0..self.figure_count(){if other==active||self.figure(other).kind==Kind::Circle{continue;}let target=self.figure(other);let edges=if target.points.len()==2{1}else{target.points.len()};
            for i in 0..original.points.len(){if fixed.contains(&i){continue;}for edge in 0..edges{let a=target.points[edge];let b=target.points[(edge+1)%target.points.len()];let(q,t,d)=project_segment(original.points[i],a,b);if t>0.02&&t<0.98&&d<=radius{candidates.push((d,i,other,edge,q));}}}
        }
        candidates.sort_by(|a,b|a.0.total_cmp(&b.0));
        for(_,i,other,edge,q)in candidates{
            let mut child=original.clone();child.extra.clear();child.joins.clear();
            let mut placed=child.move_point(i,q[0],q[1])&&len(sub(child.points[i],q))<0.01&&fixed.iter().all(|&j|len(sub(child.points[j],original.points[j]))<0.01);
            if !placed&&fixed.is_empty(){child=original.clone();child.extra.clear();child.joins.clear();placed=child.align_vertex(i,q);}
            if !placed&&fixed.len()==1{
                let pivot=original.points[*fixed.iter().next().unwrap()];let target=self.figure(other);let a=target.points[edge];let b=target.points[(edge+1)%target.points.len()];
                if project_segment(pivot,a,b).2<0.1{let v=sub(original.points[i],pivot);let w=sub(q,pivot);let angle=(v[0]*w[1]-v[1]*w[0]).atan2(dot(v,w)).to_degrees();child=original.clone();child.extra.clear();child.joins.clear();placed=child.rotate(angle,pivot);}
            }
            if !placed||fixed.iter().any(|&j|len(sub(child.points[j],original.points[j]))>0.01){continue;}
            let target=self.figure(other);let(_,t,d)=project_segment(child.points[i],target.points[edge],target.points[(edge+1)%target.points.len()]);
            if d>0.05||!(0. ..=1.).contains(&t){continue;}
            let mut draft=self.clone();draft.set_figure(active,child);if draft.sync_joins(active)&&draft.validate().is_ok(){*self=draft;return Ok(true);}
        }
        Ok(false)
    }
    pub fn fuse_nearby(&mut self)->Result<usize,String>{
        let mut count=0;
        for active in 0..self.figure_count(){for _ in 0..16{let n=self.fuse_active_nearby(active,12.)?;if n==0{break;}count+=n;}}
        Ok(count)
    }
    /// Propagate through the shared-vertex graph from the edited figure.
    pub fn sync_joins(&mut self,active:usize)->bool{
        let before=self.clone();let count=self.figure_count();if active>=count{return false;}
        self.joins=self.joins.clone().into_iter().filter(|&[a,i,b,j]|a<count&&b<count&&i<self.figure(a).points.len()&&j<self.figure(b).points.len()).collect();
        let mut reached=vec![false;count];reached[active]=true;let mut queue=vec![active];let mut at=0;
        while at<queue.len(){let source=queue[at];at+=1;for [a,i,b,j]in self.joins.clone(){
            let(si,target,ti)=if a==source{(i,b,j)}else if b==source{(j,a,i)}else{continue;};
            if reached[target]{continue;}
            let p=self.figure(source).points[si];let name=self.figure(source).names[si].clone();let offset=self.figure(source).label_offset(si);
            let mut other=self.figure(target).clone();other.extra.clear();other.joins.clear();
            if !other.align_vertex(ti,p){*self=before;return false;}other.names[ti]=name;other.set_label_offset(ti,offset);
            if other.validate().is_err(){*self=before;return false;}self.set_figure(target,other);reached[target]=true;queue.push(target);
        }}
        if self.joins.iter().any(|&[a,i,b,j]|len(sub(self.figure(a).points[i],self.figure(b).points[j]))>0.05){*self=before;return false;}true
    }
    pub fn figure_count(&self) -> usize {
        1 + self.extra.len()
    }
    pub fn figure(&self, index: usize) -> &Self {
        if index == 0 {
            self
        } else {
            self.extra.get(index - 1).unwrap_or(self)
        }
    }
    pub fn set_figure(&mut self, index: usize, mut figure: Self) {
        figure.extra.clear();
        figure.joins.clear();
        if index == 0 {
            let joins=std::mem::take(&mut self.joins);
            let extra = std::mem::take(&mut self.extra);
            let opts = (self.width_cm, self.square_cm, self.show_grid, self.snap);
            *self = figure;
            self.extra = extra;
            self.joins = joins;
            (self.width_cm, self.square_cm, self.show_grid, self.snap) = opts;
        } else if let Some(slot) = self.extra.get_mut(index - 1) {
            *slot = figure;
        }
    }
    pub fn add_figure(&mut self, kind: Kind) -> Result<usize, String> {
        if self.extra.len() >= 11 {
            return Err("Douze figures maximum dans un dessin.".into());
        }
        let mut g = Self::preset(kind);
        g.width_cm = self.width_cm;
        g.square_cm = self.square_cm;
        let used: usize =
            self.names.len() + self.extra.iter().map(|g| g.names.len()).sum::<usize>();
        for (i, name) in g.names.iter_mut().enumerate() {
            let n = used + i;
            *name = if n < 26 {
                ((b'A' + n as u8) as char).to_string()
            } else {
                format!("{}{}", (b'A' + (n % 26) as u8) as char, n / 26 + 1)
            };
        }
        g.translate(35., -8.);
        self.extra.push(g);
        Ok(self.extra.len())
    }
    pub fn remove_figure(&mut self, index: usize) -> bool {
        if self.extra.is_empty() {
            return false;
        }
        if index == 0 {
            let next = self.extra.remove(0);
            self.set_figure(0, next);
        } else if index <= self.extra.len() {
            self.extra.remove(index - 1);
        } else {
            return false;
        }
        self.joins.clear();
        true
    }
    pub fn grid_step(&self) -> f32 {
        520. * self.square_cm / self.width_cm
    }
    pub fn edge_cm(&self, edge: usize) -> f32 {
        if edge >= self.points.len() {
            return 0.;
        }
        len(sub(
            self.points[(edge + 1) % self.points.len()],
            self.points[edge],
        )) * self.width_cm
            / 520.
    }
    pub fn set_edge_cm(&mut self, edge: usize, cm: f32) -> bool {
        if !cm.is_finite() || cm <= 0. || edge >= self.points.len() {
            return false;
        }
        let target = cm * 520. / self.width_cm;
        if matches!(self.kind, Kind::Isosceles | Kind::RightTriangle) && edge > 0 {
            let a = self.points[0];
            let b = self.points[1];
            let v = sub(b, a);
            let base = len(v);
            let normal = [-v[1] / base, v[0] / base];
            let sign = dot(sub(self.points[2], a), normal).signum();
            let (origin, h) = if self.kind == Kind::Isosceles {
                if target <= base / 2. {
                    return false;
                }
                (
                    mul(add(a, b), 0.5),
                    (target * target - base * base / 4.).sqrt(),
                )
            } else if edge == 1 {
                if target <= base {
                    return false;
                }
                (a, (target * target - base * base).sqrt())
            } else {
                (a, target)
            };
            let p = add(origin, mul(normal, h * sign));
            return self.move_point(2, p[0], p[1]);
        }
        let edge = if matches!(self.kind, Kind::Square | Kind::Rhombus | Kind::Equilateral) {
            0
        } else if matches!(self.kind, Kind::Rectangle | Kind::Parallelogram) {
            edge % 2
        } else {
            edge
        };
        let a = self.points[edge];
        let b = self.points[(edge + 1) % self.points.len()];
        let v = sub(b, a);
        let p = add(a, mul(v, target / len(v)));
        self.move_point((edge + 1) % self.points.len(), p[0], p[1])
    }
    pub fn translate(&mut self, dx: f32, dy: f32) -> bool {
        if !dx.is_finite() || !dy.is_finite() {
            return false;
        }
        let mut next = self.clone();
        for p in &mut next.points {
            p[0] += dx;
            p[1] += dy;
        }
        if next.validate().is_err() {
            return false;
        }
        *self = next;
        true
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.label_offsets.len()>self.points.len() || self.label_offsets.iter().flatten().any(|v|!v.is_finite() || v.abs()>70.) || self.joins.len()>128 {return Err("Étiquettes ou points communs invalides".into());}
        for &[a,i,b,j] in &self.joins {if a>=self.figure_count() || b>=self.figure_count() || i>=self.figure(a).points.len() || j>=self.figure(b).points.len() || a==b {return Err("Point commun invalide".into());}}
        if self.extra.len() > 11 || self.extra.iter().any(|g| !g.extra.is_empty()) {
            return Err("Composition trop complexe.".into());
        }
        if !self.width_cm.is_finite()
            || !(3. ..=26.).contains(&self.width_cm)
            || !self.square_cm.is_finite()
            || !(0.2..=2.).contains(&self.square_cm)
        {
            return Err("Largeur ou échelle invalide.".into());
        }
        for (i, g) in self.extra.iter().enumerate() {
            g.validate()
                .map_err(|e| format!("Figure {} : {e}", i + 2))?;
        }
        let n = self.points.len();
        let expected = if matches!(self.kind, Kind::Segment | Kind::Circle) {
            2
        } else if matches!(
            self.kind,
            Kind::Triangle | Kind::RightTriangle | Kind::Isosceles | Kind::Equilateral
        ) {
            3
        } else {
            4
        };
        if n != expected
            || self.names.len() != n
            || self.ticks.len() != n
            || self.bisectors.len() != n
            || self.midpoints.len() != n
            || self.right_angles.len() != n
        {
            return Err("Figure incomplète".into());
        }
        if self.points.iter().flatten().any(|v| !v.is_finite())
            || self
                .points
                .iter()
                .any(|p| p[0] < 15. || p[0] > 505. || p[1] < 15. || p[1] > 305.)
        {
            return Err("Garde les points dans la zone de tracé.".into());
        }
        for i in 0..n {
            if len(sub(self.points[i], self.points[(i + 1) % n])) < 15. {
                return Err("Éloigne les sommets.".into());
            }
            if self.names[i].trim().is_empty()
                || self.names[i].chars().count() > 6
                || self.ticks[i] > 3
                || self.names[..i].contains(&self.names[i])
            {
                return Err("Nom ou codage invalide".into());
            }
            if self.right_angles[i] && !self.is_right(i) {
                return Err("Un angle droit doit mesurer 90°.".into());
            }
        }
        let mut constrained = self.clone();
        constrained.constrain();
        if constrained
            .points
            .iter()
            .zip(&self.points)
            .any(|(a, b)| len(sub(*a, *b)) > 0.05)
        {
            return Err("La figure ne respecte pas son modèle.".into());
        }
        if n == 4 {
            let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
                let u = sub(b, a);
                let v = sub(c, a);
                u[0] * v[1] - u[1] * v[0]
            };
            let cuts = |a, b, c, d| {
                cross(a, b, c) * cross(a, b, d) < 0. && cross(c, d, a) * cross(c, d, b) < 0.
            };
            if cuts(
                self.points[0],
                self.points[1],
                self.points[2],
                self.points[3],
            ) || cuts(
                self.points[1],
                self.points[2],
                self.points[3],
                self.points[0],
            ) {
                return Err("Les côtés du quadrilatère se croisent.".into());
            }
        }
        if self.kind == Kind::Circle {
            let c = self.points[0];
            let r = len(sub(self.points[1], c));
            if c[0] - r < 15. || c[0] + r > 505. || c[1] - r < 15. || c[1] + r > 305. {
                return Err("Le cercle dépasse de la zone de tracé.".into());
            }
        }
        let area = (0..n)
            .map(|i| {
                let a = self.points[i];
                let b = self.points[(i + 1) % n];
                a[0] * b[1] - b[0] * a[1]
            })
            .sum::<f32>()
            .abs();
        if n > 2 && area < 300. {
            return Err("Les points sont presque alignés.".into());
        }
        Ok(())
    }
    fn figure_graphic(&self) -> Result<Graphic, String> {
        self.validate()?;
        let mut items = Vec::new();
        let ink = Rgb(30, 49, 73);
        let blue = Rgb(37, 99, 206);
        let teal = Rgb(0, 132, 120);
        let n = self.points.len();
        if self.kind == Kind::Circle {
            let c = self.points[0];
            let r = len(sub(self.points[1], c));
            items.push(GraphicItem::Shape {
                kind: ShapeKind::Ellipse,
                rect: [c[0] - r, c[1] - r, r * 2., r * 2.],
                fill: None,
                stroke: Some(ink),
                stroke_width: 1.6,
            });
        }
        let mut line = |a: [f32; 2], b: [f32; 2], color: Rgb, width: f32| {
            items.push(GraphicItem::Path {
                segs: vec![PathSeg::Move(a[0], a[1]), PathSeg::Line(b[0], b[1])],
                fill: None,
                stroke: Some(color),
                stroke_width: width,
            })
        };
        for i in 0..if n == 2 { 1 } else { n } {
            let a = self.points[i];
            let b = self.points[(i + 1) % n];
            line(a, b, ink, 1.6);
            if self.bisectors[i] {
                let mid = mul(add(a, b), 0.5);
                let v = sub(b, a);
                let normal = [-v[1] / len(v), v[0] / len(v)];
                let start = add(mid, mul(normal, -400.));
                for j in 0..100 {
                    let c = add(start, mul(normal, j as f32 * 8.));
                    let d = add(c, mul(normal, 4.));
                    if [c, d]
                        .iter()
                        .all(|p| p[0] >= 18. && p[0] <= 502. && p[1] >= 18. && p[1] <= 302.)
                    {
                        line(c, d, teal, 1.);
                    }
                }
            }
        }
        if self.diagonals && n == 4 {
            line(self.points[0], self.points[2], Rgb(130, 145, 165), 1.);
            line(self.points[1], self.points[3], Rgb(130, 145, 165), 1.);
        }
        for i in 0..n {
            let a = self.points[i];
            let b = self.points[(i + 1) % n];
            let mid = mul(add(a, b), 0.5);
            let v = sub(b, a);
            let unit = mul(v, 1. / len(v));
            let normal = [-unit[1], unit[0]];
            for j in 0..self.ticks[i] {
                let c = add(
                    mid,
                    mul(unit, (j as f32 - (self.ticks[i] as f32 - 1.) / 2.) * 5.),
                );
                items.push(GraphicItem::Path {
                    segs: vec![
                        PathSeg::Move(c[0] - normal[0] * 5., c[1] - normal[1] * 5.),
                        PathSeg::Line(c[0] + normal[0] * 5., c[1] + normal[1] * 5.),
                    ],
                    fill: None,
                    stroke: Some(blue),
                    stroke_width: 1.5,
                });
            }
            if self.midpoints[i] || self.bisectors[i] {
                items.push(GraphicItem::Shape {
                    kind: ShapeKind::Ellipse,
                    rect: [mid[0] - 2., mid[1] - 2., 4., 4.],
                    fill: Some(teal),
                    stroke: None,
                    stroke_width: 0.,
                });
                items.push(GraphicItem::Text {
                    rect: [mid[0] + 6., mid[1] - 21., 32., 15.],
                    text: format!("M{}", i + 1),
                    size: 10.,
                    color: teal,
                    bold: false,
                    align: TextAlign::Left,
                    font: Some("Arial".into()),
                });
                // Cross codes distinguish the equal halves from whole-edge tick codes.
                // Each side gets a different number of crosses: no equality is implied
                // between halves of unrelated sides.
                for center in [mul(add(a, mid), 0.5), mul(add(mid, b), 0.5)] {
                    for j in 0..=i {
                        let c = add(center, mul(unit, (j as f32 - i as f32 / 2.) * 6.));
                        for sign in [-1., 1.] {
                            let d = add(mul(unit, 3.), mul(normal, sign * 3.));
                            items.push(GraphicItem::Path {
                                segs: vec![
                                    PathSeg::Move(c[0] - d[0], c[1] - d[1]),
                                    PathSeg::Line(c[0] + d[0], c[1] + d[1]),
                                ],
                                fill: None,
                                stroke: Some(teal),
                                stroke_width: 1.,
                            });
                        }
                    }
                }
                if self.bisectors[i] {
                    let p1 = add(mid, mul(unit, 8.));
                    let p2 = add(p1, mul(normal, 8.));
                    let p3 = add(mid, mul(normal, 8.));
                    items.push(GraphicItem::Path {
                        segs: vec![
                            PathSeg::Move(p1[0], p1[1]),
                            PathSeg::Line(p2[0], p2[1]),
                            PathSeg::Line(p3[0], p3[1]),
                        ],
                        fill: None,
                        stroke: Some(teal),
                        stroke_width: 1.,
                    });
                }
            }
            if self.right_angles[i] {
                let prev = sub(self.points[(i + n - 1) % n], a);
                let u = mul(prev, 10. / len(prev));
                let q = mul(v, 10. / len(v));
                let p1 = add(a, u);
                let p2 = add(p1, q);
                let p3 = add(a, q);
                items.push(GraphicItem::Path {
                    segs: vec![
                        PathSeg::Move(p1[0], p1[1]),
                        PathSeg::Line(p2[0], p2[1]),
                        PathSeg::Line(p3[0], p3[1]),
                    ],
                    fill: None,
                    stroke: Some(blue),
                    stroke_width: 1.2,
                });
            }
            items.push(GraphicItem::Shape {
                kind: ShapeKind::Ellipse,
                rect: [a[0] - 2., a[1] - 2., 4., 4.],
                fill: Some(blue),
                stroke: None,
                stroke_width: 0.,
            });
            items.push(GraphicItem::Text {
                rect: { let o=self.label_offset(i);[a[0] - 18.+o[0], a[1] - 23.+o[1], 36., 16.] },
                text: self.names[i].clone(),
                size: 12.,
                color: ink,
                bold: true,
                align: TextAlign::Center,
                font: Some("Arial".into()),
            });
            if self.lengths && (n > 2 || i == 0) {
                items.push(GraphicItem::Text {
                    rect: [(mid[0] + normal[0]*64. - 30.).clamp(2.,458.), (mid[1] + normal[1]*32. - 7.).clamp(2.,303.), 60., 15.],
                    text: format!("{:.2} cm", self.edge_cm(i)).replace('.', ","),
                    size: 10.,
                    color: ink,
                    bold: false,
                    align: TextAlign::Center,
                    font: Some("Arial".into()),
                });
            }
        }
        Ok(Graphic {
            kind: GraphicKind::Diagram,
            w: 520.,
            h: 320.,
            items,
            app_data: Some(
                serde_json::to_string(&Model {
                    version: 2,
                    geometry: self.clone(),
                })
                .map_err(|e| e.to_string())?,
            ),
            ..Default::default()
        })
    }
    pub fn graphic(&self) -> Result<Graphic, String> {
        self.validate()?;
        let mut single = self.clone();
        single.extra.clear();
        single.joins.clear();
        let mut graphic = single.figure_graphic()?;
        for (index, other) in self.extra.iter().enumerate() {
            let mut other = other.clone();
            other.width_cm = self.width_cm;
            other.square_cm = self.square_cm;
            let mut items=other.figure_graphic()?.items;
            items.retain(|item|!matches!(item,GraphicItem::Text{text,bold:true,..} if self.joins.iter().any(|&[_,_,b,j]|b==index+1 && other.names.get(j)==Some(text))));
            items.retain(|item|!matches!(item,GraphicItem::Text{text,bold:true,..}if other.names.iter().enumerate().any(|(j,n)|n==text&&std::iter::once(self).chain(self.extra.iter().take(index)).any(|f|f.names.iter().enumerate().any(|(k,name)|name==n&&len(sub(f.points[k],other.points[j]))<0.1)))));
            graphic.items.extend(items);
        }
        if self.show_grid {
            let mut grid = Vec::new();
            let step = self.grid_step();
            for (vertical, limit) in [(true, 520.), (false, 320.)] {
                let mut at = step;
                while at < limit {
                    grid.push(GraphicItem::Path {
                        segs: if vertical {
                            vec![PathSeg::Move(at, 0.), PathSeg::Line(at, 320.)]
                        } else {
                            vec![PathSeg::Move(0., at), PathSeg::Line(520., at)]
                        },
                        fill: None,
                        stroke: Some(Rgb(218, 228, 241)),
                        stroke_width: 0.5,
                    });
                    at += step;
                }
            }
            grid.extend(graphic.items);
            graphic.items = grid;
        }
        let mut captions:Vec<(String,[f32;4])>=Vec::new();
        graphic.items.retain(|item|{if let GraphicItem::Text{rect,text,bold:true,..}=item{if captions.iter().any(|(t,r)|t==text && (r[0]-rect[0]).abs()<1. && (r[1]-rect[1]).abs()<1.){return false;}captions.push((text.clone(),*rect));}true});
        // Point and measure captions keep a readable printed size at compact widths.
        let scale = 520. / (self.width_cm * 72. / 2.54);
        for item in &mut graphic.items {
            if let GraphicItem::Text { size, rect, .. } = item {
                let center = rect[0] + rect[2] / 2.;
                let top = rect[1];
                *size *= scale;
                rect[0] = center - rect[2] * scale / 2.;
                rect[2] *= scale;
                rect[1] = top;
                rect[3] *= scale;
            }
        }
        graphic.app_data = Some(
            serde_json::to_string(&Model {
                version: 2,
                geometry: self.clone(),
            })
            .map_err(|e| e.to_string())?,
        );
        Ok(graphic)
    }
    pub fn object(&self, available: f32) -> Result<InlineObject, String> {
        let w = self.width_cm * 72. / 2.54;
        if !available.is_finite() || available < 100. || w > available + 0.5 {
            return Err(
                "Le dessin est trop large pour la page : réduis sa largeur dans l’atelier.".into(),
            );
        }
        Ok(InlineObject::Graphic {
            w,
            h: w * 320. / 520.,
            alt: "Dessin de géométrie composé et modifiable".into(),
            float: Float::default(),
            graphic: Arc::new(self.graphic()?),
        })
    }
}

pub fn model(object: &InlineObject) -> Option<Geometry> {
    let InlineObject::Graphic { graphic, .. } = object else {
        return None;
    };
    let data = graphic.app_data.as_ref()?;
    if data.len() > 128_000 {
        return None;
    }
    let mut m: Model = serde_json::from_str(data).ok()?;
    if let InlineObject::Graphic { w, .. } = object {
        let actual = *w * 2.54 / 72.;
        if (actual - m.geometry.width_cm).abs() > 0.001 {
            m.geometry.width_cm = actual;
        }
    }
    ((m.version == 1 || m.version == 2) && m.geometry.validate().is_ok()).then_some(m.geometry)
}
pub fn selected(s: &Session) -> Option<(Pos, Geometry)> {
    for p in [&s.sel.anchor, &s.sel.focus] {
        for off in [Some(p.off), p.off.checked_sub('\u{fffc}'.len_utf8())]
            .into_iter()
            .flatten()
        {
            let pos = Pos { off, ..p.clone() };
            if let Some(m) = s
                .doc
                .para_at(&pos)
                .and_then(|p| p.object_at(off))
                .and_then(model)
            {
                return Some((pos, m));
            }
        }
    }
    None
}
pub fn apply(s: &mut Session, t: &Geometry) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let width = s
        .doc
        .sections()
        .first()
        .map(|(_, p)| p.text_width())
        .unwrap_or(468.);
    let mut obj = t.object(width)?;
    let snapshot = s.edit_snapshot();
    s.checkpoint("Créer ou modifier le dessin de géométrie");
    let result = (|| {
        if let Some((pos, _)) = selected(s) {
            let p = s
                .doc
                .para_mut(pos.story, &pos.path)
                .map_err(|e| e.to_string())?;
            let slot = p.object_at_mut(pos.off).ok_or("Figure introuvable")?;
            if let (
                InlineObject::Graphic { float: old, .. },
                InlineObject::Graphic { float: new, .. },
            ) = (&*slot, &mut obj)
            {
                *new = old.clone();
            }
            *slot = obj;
            p.touch();
            s.sel = Selection {
                anchor: pos.clone(),
                focus: Pos {
                    off: pos.off + '\u{fffc}'.len_utf8(),
                    ..pos
                },
            };
        } else {
            let (a, b) = s.sel.ordered();
            let (a, b) = (a.clone(), b.clone());
            let props = s.typing_props();
            let at = if a == b {
                a
            } else {
                s.doc.delete_range(&a, &b).map_err(|e| e.to_string())?
            };
            let end = s
                .doc
                .insert_object(&at, obj, &props)
                .map_err(|e| e.to_string())?;
            s.sel = Selection {
                anchor: at,
                focus: end,
            };
        }
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(snapshot);
    }
    result
}
/// Move our saved diagram on its current page. Wordcraft's generic Arrange
/// command freezes foreign charts; our native model and ODT fallback support it.
pub fn move_on_page(s: &mut Session, x: f32, y: f32, page: usize) -> Result<(), String> {
    if !x.is_finite() || !y.is_finite() {
        return Err("Position invalide.".into());
    }
    let (pos, _) = selected(s).ok_or("Sélectionne le dessin à déplacer.")?;
    if pos.path.0.len() != 1 {
        return Err("Dans une fiche, déplace la fiche entière.".into());
    }
    let layout = s.layout().clone();
    let current=layout.pages.iter().position(|p|p.items.iter().any(|item|matches!(item,wordcraft_engine::layout::Placed::Graphic{story,path,off,..}|wordcraft_engine::layout::Placed::Object{story,path,off,..}if *story==pos.story && *path==pos.path && *off==pos.off))).ok_or("Dessin non composé.")?;
    if current != page {
        return Err("Déplace le dessin dans sa page actuelle.".into());
    }
    let pg = layout.pages.get(page).ok_or("Page introuvable")?;
    let object = s
        .doc
        .para_at(&pos)
        .and_then(|p| p.object_at(pos.off))
        .ok_or("Dessin introuvable")?;
    let InlineObject::Graphic { w, h, .. } = object else {
        return Err("Dessin introuvable".into());
    };
    let floor = if page == 0 && crate::core::School::read(&s.doc).banner_visible() {
        s.doc
            .body
            .first()
            .and_then(|b| b.as_table())
            .map(crate::core::banner_height)
            .unwrap_or(0.)
            + 8.
    } else {
        0.
    };
    let x = x.clamp(0., (pg.w - w).max(0.));
    let y = y.clamp(floor, (pg.h - h).max(floor));
    let snapshot = s.edit_snapshot();
    s.checkpoint("Déplacer le dessin de géométrie");
    let result = (|| {
        let p = s
            .doc
            .para_mut(pos.story, &pos.path)
            .map_err(|e| e.to_string())?;
        let Some(InlineObject::Graphic { float, .. }) = p.object_at_mut(pos.off) else {
            return Err("Dessin introuvable".into());
        };
        float.wrap = wordcraft_doc::para::Wrap::Square;
        float.h_rel = wordcraft_doc::para::Anchor::Page;
        float.v_rel = wordcraft_doc::para::Anchor::Page;
        float.h_align = None;
        float.v_align = None;
        float.x = x;
        float.y = y;
        float.dist = 8.;
        float.dist_top = 4.;
        float.dist_bottom = 4.;
        p.touch();
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(snapshot);
    }
    result
}
/// Remove only the selected geometry object, with one undo step.
pub fn delete(s: &mut Session) -> Result<(), String> {
    let (pos, _) = selected(s).ok_or("Sélectionne une figure")?;
    let end = Pos {
        off: pos.off + '\u{fffc}'.len_utf8(),
        ..pos.clone()
    };
    let snapshot = s.edit_snapshot();
    s.checkpoint("Supprimer la figure");
    match s.doc.delete_range(&pos, &end) {
        Ok(at) => {
            s.sel = Selection::caret(at);
            s.touch();
            s.relayout();
            Ok(())
        }
        Err(e) => {
            s.restore(snapshot);
            Err(e.to_string())
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
        len(sub(a, b))
    }
    #[test]
    fn presets_and_constrained_drag_are_mathematically_consistent() {
        for (kind, _) in KINDS {
            let mut g = Geometry::preset(*kind);
            g.validate().unwrap();
            assert!(g.move_point(0, g.points[0][0] + 4., g.points[0][1] - 4.));
            g.validate().unwrap();
            let before = g.clone();
            assert!(!g.move_point(1, f32::NAN, 10.));
            assert_eq!(g, before);
        }
        let mut g = Geometry::preset(Kind::Rectangle);
        assert!(g.move_point(1, 340., 90.));
        for i in 0..4 {
            assert!(g.is_right(i));
        }
        assert!(g.move_point(2, 330., 230.));
        for i in 0..4 {
            assert!(g.is_right(i));
        }
        for kind in [Kind::Square, Kind::Rhombus, Kind::Equilateral] {
            let g = Geometry::preset(kind);
            let l = distance(g.points[0], g.points[1]);
            for i in 0..g.points.len() {
                assert!(
                    (distance(g.points[i], g.points[(i + 1) % g.points.len()]) - l).abs() < 0.01
                );
            }
        }
        let mut g = Geometry::preset(Kind::Isosceles);
        assert!(g.move_point(2, 290., 95.));
        assert!(
            (distance(g.points[0], g.points[2]) - distance(g.points[1], g.points[2])).abs() < 0.01
        );
    }
    #[test]
    fn impossible_geometry_and_false_right_angle_are_rejected() {
        let mut g = Geometry::preset(Kind::Triangle);
        g.right_angles[2] = true;
        assert!(g.validate().is_err());
        let mut g = Geometry::preset(Kind::Rectangle);
        g.points[2][0] += 20.;
        assert!(g.validate().is_err());
        let mut g = Geometry::preset(Kind::Circle);
        g.points[1] = [500., 300.];
        assert!(g.validate().is_err());
    }
    #[test]
    fn constructions_roundtrip_edit_delete_undo_and_real_exports() {
        let mut s = Session::new(crate::core::new_document(&Default::default()).unwrap());
        s.sel = Selection::caret(crate::core::writing_position(&s.doc));
        let before = s.doc.clone();
        let mut g = Geometry::default();
        g.bisectors[0] = true;
        g.midpoints[1] = true;
        apply(&mut s, &g).unwrap();
        assert_eq!(selected(&s).unwrap().1, g);
        let original = s.doc.clone();
        let restored = crate::storage::decode(&crate::storage::encode(&s.doc).unwrap()).unwrap();
        assert_eq!(restored, s.doc);
        let odt = crate::odt_project::encode(&s.doc).unwrap();
        assert_eq!(crate::odt_project::open("figure.odt", &odt).unwrap(), s.doc);
        assert!(
            crate::exporters::bytes("figure.pdf", &s.doc)
                .unwrap()
                .starts_with(b"%PDF")
        );
        assert!(g.move_point(2, 260., 100.));
        apply(&mut s, &g).unwrap();
        assert_eq!(selected(&s).unwrap().1, g);
        s.undo();
        assert_eq!(s.doc, original);
        delete(&mut s).unwrap();
        s.undo();
        assert_eq!(s.doc, original);
        s.undo();
        assert_eq!(s.doc, before);
    }
    #[test]
    fn all_helpers_become_editable_cards_and_custom_steps_survive() {
        for t in crate::college_tools::TOOLS {
            let mut s = Session::new(crate::core::new_document(&Default::default()).unwrap());
            s.sel = Selection::caret(crate::core::writing_position(&s.doc));
            let before = s.doc.clone();
            let mut sheet = crate::college_tools::Sheet::from_tool(t);
            sheet
                .fields
                .push(("Mon étape personnalisée".into(), "Ma consigne".into()));
            crate::college_tools::insert_sheet(&mut s, t.id, &sheet).unwrap();
            assert!(
                s.doc
                    .plain_text(wordcraft_doc::StoryRef::Body)
                    .contains("Mon étape personnalisée")
            );
            assert!(s.doc.body.iter().filter_map(|b| b.as_table()).any(|t| {
                t.props
                    .caption
                    .as_deref()
                    .is_some_and(|c| c.starts_with("Écrinator · fiche "))
                    && t.rows.len() == 1
                    && t.rows[0].cells.len() == 1
            }));
            s.undo();
            assert_eq!(s.doc, before);
        }
    }
}
