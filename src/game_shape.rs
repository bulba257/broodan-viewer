//! The playing field is one connected rounded polygon: the complement of
//! the UI frame and all solid obstacle rectangles. Its SINGLE outline is
//! therefore also the outline of the wall union, including lateral joins.
use crate::game::Game;
pub type P=[f32;2];
fn dist(a:P,b:P)->f32{(a[0]-b[0]).hypot(a[1]-b[1])}
fn cross(a:P,b:P,c:P)->f32{(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])}
fn add(v:&mut Vec<P>,p:P){if v.last().map_or(true,|q|dist(*q,p)>1e-7){v.push(p)}}
/// Shape one physical pixel INSIDE all four viewport sides. This avoids
/// half-pixel clipping on Win32/WGL drivers and child-window regions. Obstacle tips and
/// widths remain the exact physics positions, aside from tiny fillets.
pub fn contour(g:&Game,w:i32,h:i32,corner_px:f32)->Vec<P>{
 let a=g.aspect.max(0.1);let (w,h)=(w.max(1)as f32,h.max(1)as f32);
 let inset_px=1.0;
 let lx=-a+2.*a*inset_px/w;let rx=a-2.*a*inset_px/w;let by=-1.+2.*inset_px/h;let ty=1.-2.*inset_px/h;
 if rx-lx<1e-6||ty-by<1e-6{return Vec::new()}
 let mut gates:Vec<[f32;4]>=g.obstacles.iter().filter_map(|ob|{
  let l=(ob.x-ob.width*0.5).max(lx);let r=(ob.x+ob.width*0.5).min(rx);
  (r>l+1e-6).then_some([l,r,(ob.gap_y-ob.half_gap).clamp(by,ty),(ob.gap_y+ob.half_gap).clamp(by,ty)])
 }).collect();
 gates.sort_by(|a,b|a[0].total_cmp(&b[0]));
 let mut path=Vec::with_capacity(gates.len()*8+4);
 let top_left=gates.first().filter(|v|v[0]<=lx+1e-6).map_or(ty,|v|v[3]);
 add(&mut path,[lx,top_left]);
 for &[l,r,_,t] in &gates{
  if l>lx+1e-6{add(&mut path,[l,ty]);add(&mut path,[l,t]);}
  add(&mut path,[r,t]);if r<rx-1e-6{add(&mut path,[r,ty]);}
 }
 if path.last().is_some_and(|p|p[0]<rx-1e-6){add(&mut path,[rx,ty]);}
 let bottom_right=gates.last().filter(|v|v[1]>=rx-1e-6).map_or(by,|v|v[2]);
 add(&mut path,[rx,bottom_right]);
 for &[l,r,b,_] in gates.iter().rev(){
  if r<rx-1e-6{add(&mut path,[r,by]);add(&mut path,[r,b]);}
  add(&mut path,[l,b]);if l>lx+1e-6{add(&mut path,[l,by]);}
 }
 if path.last().is_some_and(|p|p[0]>lx+1e-6){add(&mut path,[lx,by]);}
 if path.len()>1&&dist(path[0],*path.last().unwrap())<1e-7{path.pop();}
 // Remove collinear points, including exact edge contacts.
 let mut i=0;while path.len()>3&&i<path.len(){let n=path.len();let p=path[(i+n-1)%n];let q=path[i];let r=path[(i+1)%n];let dir=(q[0]-p[0])*(r[0]-q[0])+(q[1]-p[1])*(r[1]-q[1]);
  if cross(p,q,r).abs()<1e-9&&dir>=0.{path.remove(i);i=0;}else{i+=1;}}
 let radius=(2.*corner_px/h).clamp(0.0001,0.11);
 let mut out=Vec::with_capacity(path.len()*7);
 for i in 0..path.len(){
  let n=path.len();let p=path[(i+n-1)%n];let q=path[i];let r=path[(i+1)%n];
  let a=dist(p,q);let b=dist(q,r);if a<1e-7||b<1e-7{continue}
  let u=[(q[0]-p[0])/a,(q[1]-p[1])/a];let v=[(r[0]-q[0])/b,(r[1]-q[1])/b];
  let f=radius.min(a*0.47).min(b*0.47);
  let center=[q[0]-u[0]*f+v[0]*f,q[1]-u[1]*f+v[1]*f];
  for k in 0..=7{let th=k as f32/7.*std::f32::consts::FRAC_PI_2;let(s,c)=th.sin_cos();
   add(&mut out,[center[0]+f*(u[0]*s-v[0]*c),center[1]+f*(u[1]*s-v[1]*c)]);}
 }
 out
}
/// A filled, one-pixel inward ribbon (rather than driver-dependent GL
/// line smoothing). All four edge strokes now occupy real pixel area wholly
/// inside the viewport, including the last two rows/columns on Windows.
pub fn stroke_inner(path:&[P],aspect:f32,w:i32,h:i32,thickness_px:f32)->Vec<P>{
 if path.len()<3{return vec![]}
 let sx=w.max(1)as f32/(2.*aspect.max(0.1));let sy=h.max(1)as f32*0.5;
 let n=path.len();
 let signed:f64=(0..n).map(|i|{let p=path[i];let q=path[(i+1)%n];p[0]as f64*q[1]as f64-p[1]as f64*q[0]as f64}).sum();
 let sign=if signed<0.{-1.}else{1.};
 let norm=|u:P|{let d=u[0].hypot(u[1]);if d>1e-9{[u[0]/d,u[1]/d]}else{[0.,0.]}};
 let normal=|u:P|[-sign*u[1],sign*u[0]];
 let mut out=Vec::with_capacity(n);
 for i in 0..n{
  let p=path[(i+n-1)%n];let q=path[i];let r=path[(i+1)%n];
  let n0=normal(norm([(q[0]-p[0])*sx,(q[1]-p[1])*sy]));
  let n1=normal(norm([(r[0]-q[0])*sx,(r[1]-q[1])*sy]));
  let mut bis=norm([n0[0]+n1[0],n0[1]+n1[1]]);
  if bis[0].abs()+bis[1].abs()<1e-8{bis=n1;}
  let scale=(thickness_px/(bis[0]*n0[0]+bis[1]*n0[1]).abs().max(0.5)).min(thickness_px*2.);
  out.push([q[0]+bis[0]*scale/sx,q[1]+bis[1]*scale/sy]);
 }
 out
}
/// Ear clipping for a simple polygon, clockwise or counterclockwise.
/// Each gate contributes only local vertices. Never overdraw a filled wall.
pub fn triangles(v:&[P])->Vec<[usize;3]>{
 if v.len()<3{return vec![]}
 let area:f64=(0..v.len()).map(|i|{let p=v[i];let q=v[(i+1)%v.len()];p[0]as f64*q[1]as f64-p[1]as f64*q[0]as f64}).sum();
 let sign=if area<0.{-1.}else{1.};let mut ids:Vec<usize>=(0..v.len()).collect();let mut tris=Vec::with_capacity(ids.len()-2);
 while ids.len()>3{
  let n=ids.len();let mut ear=None;
  for k in 0..n{
   let a=ids[(k+n-1)%n];let b=ids[k];let c=ids[(k+1)%n];
   if cross(v[a],v[b],v[c])*sign<=1e-10{continue}
   if ids.iter().copied().any(|p|p!=a&&p!=b&&p!=c&&cross(v[a],v[b],v[p])*sign>=-1e-9&&cross(v[b],v[c],v[p])*sign>=-1e-9&&cross(v[c],v[a],v[p])*sign>=-1e-9){continue}
   ear=Some((k,[a,b,c]));break
  }
  if let Some((k,t))=ear{tris.push(t);ids.remove(k);}else{
   // A sub-pixel degeneracy at exact alignment can leave a collinear
   // point. Drop only the least-area degeneracy, never a material edge.
   let k=(0..n).min_by(|&a,&b|{let area=|i:usize|cross(v[ids[(i+n-1)%n]],v[ids[i]],v[ids[(i+1)%n]]).abs();area(a).total_cmp(&area(b))}).unwrap();
   if cross(v[ids[(k+n-1)%n]],v[ids[k]],v[ids[(k+1)%n]]).abs()>1e-6{return Vec::new()}
   ids.remove(k);
  }
 }
 if ids.len()==3{tris.push([ids[0],ids[1],ids[2]]);}
 tris
}
#[cfg(test)]mod tests{
 use super::*;use crate::game::Obstacle;
 #[test]fn all_four_edges_have_safe_inside_stroke(){
  for &(w,h) in &[(866,677),(1082,846),(1299,1015),(1732,1354),(380,310)]{
   let mut g=Game::new();g.resize(w as f32/h as f32);g.obstacles.clear();
   let c=contour(&g,w,h,9.);let inside=stroke_inner(&c,g.aspect,w,h,1.15);
   assert_eq!(inside.len(),c.len());
   let sx=w as f32/(2.*g.aspect);let sy=h as f32*0.5;
   let bounds=|p:&[P]|p.iter().fold([f32::INFINITY,f32::NEG_INFINITY,f32::INFINITY,f32::NEG_INFINITY],|b,v|[b[0].min(v[0]),b[1].max(v[0]),b[2].min(v[1]),b[3].max(v[1])]);
   let a=bounds(&c);let b=bounds(&inside);
   for q in [(a[0]+g.aspect)*sx,(g.aspect-a[1])*sx,(a[2]+1.)*sy,(1.-a[3])*sy]{assert!((q-1.).abs()<0.01,"inset {q}")}
   for q in [(b[0]-a[0])*sx,(a[1]-b[1])*sx,(b[2]-a[2])*sy,(a[3]-b[3])*sy]{assert!((q-1.15).abs()<0.02,"width {q}")}
  }
 }
 #[test]fn continuous_side_union_and_tessellation(){
  for &(w,h) in &[(864,676),(444,430),(1900,900),(200,500)]{let mut g=Game::new();g.resize(w as f32/h as f32);
   for i in 0..101{let x=(i as f32/100.*2.4-1.2)*g.aspect;
    g.obstacles=vec![Obstacle{x,gap_y:0.2,half_gap:0.4,width:0.148,scored:false}];
    let c=contour(&g,w,h,9.);let t=triangles(&c);assert!(c.len()>8&&!t.is_empty(),"aspect={} x={} vertices={}",g.aspect,x,c.len());
    let area=(0..c.len()).map(|i|{let p=c[i];let q=c[(i+1)%c.len()];p[0]as f64*q[1]as f64-p[1]as f64*q[0]as f64}).sum::<f64>().abs()*0.5;
    let filled=t.iter().map(|a|cross(c[a[0]],c[a[1]],c[a[2]]).abs()as f64*0.5).sum::<f64>();assert!((area-filled).abs()<0.0005,"area {area} fill {filled}");
   }
  }
 }
}
