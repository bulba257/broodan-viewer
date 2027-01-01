// Right-handed, +Y up. Eye and target share the same orientation in both modes.
pub type V=[f32;3];
pub fn add(a:V,b:V)->V{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn mul(a:V,k:f32)->V{[a[0]*k,a[1]*k,a[2]*k]}
pub fn dot(a:V,b:V)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn len(a:V)->f32{dot(a,a).sqrt()}
pub fn norm(a:V)->V{let n=len(a);if n>0.{mul(a,1./n)}else{[0.;3]}}
pub fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub struct Cam{pub target:V,pub dist:f32,pub yaw:f32,pub pitch:f32,pub radius:f32,pub center:V,pub lower:f32,pub aspect:f32}
impl Cam{
 pub fn new()->Self{let mut c=Self{target:[0.;3],dist:4.,yaw:0.,pitch:0.,radius:1.,center:[0.;3],lower:-1.,aspect:1.6};c.reset();c}
 pub fn bounds(&mut self,b:[V;2]){self.center=add(mul(b[0],0.5),mul(b[1],0.5));self.radius=(len(sub(b[1],b[0]))*0.5).clamp(1e-5,1e18);self.lower=b[0][1];self.reset()}
 pub fn reset(&mut self){self.target=self.center;self.yaw=0.43;self.pitch=0.22;self.dist=self.radius/((24f32.to_radians().tan()*self.aspect.min(1.)).atan().sin())*1.06;}
 pub fn forward(&self)->V{[-self.yaw.sin()*self.pitch.cos(),-self.pitch.sin(),-self.yaw.cos()*self.pitch.cos()]}
 pub fn right(&self)->V{[self.yaw.cos(),0.,-self.yaw.sin()]}
 pub fn up(&self)->V{cross(self.right(),self.forward())}
 pub fn eye(&self)->V{sub(self.target,mul(self.forward(),self.dist))}
 pub fn orbit(&mut self,dx:f32,dy:f32){self.yaw=(self.yaw-dx*0.006).rem_euclid(std::f32::consts::TAU);self.pitch=(self.pitch+dy*0.006).clamp(-1.555,1.555)}
 pub fn look(&mut self,dx:f32,dy:f32){let e=self.eye();self.yaw=(self.yaw-dx*0.004).rem_euclid(std::f32::consts::TAU);self.pitch=(self.pitch+dy*0.004).clamp(-1.555,1.555);self.target=add(e,mul(self.forward(),self.dist))}
 pub fn pan(&mut self,dx:f32,dy:f32,h:f32){let u=self.dist*0.89/h.max(1.);self.target=add(self.target,add(mul(self.right(),-dx*u),mul(self.up(),dy*u)))}
 pub fn zoom(&mut self,n:f32){self.dist=(self.dist*(-n*0.16).exp()).clamp(self.radius*0.001,self.radius*500.)}
 pub fn fly(&mut self,z:f32,x:f32,y:f32,fast:bool,dt:f32){let v=add(add(mul(self.forward(),z),mul(self.right(),x)),[0.,y,0.]);let speed=self.radius*(if fast{3.0}else{0.72});self.target=add(self.target,mul(norm(v),speed*dt.clamp(0.,0.1)))}
 pub fn view(&self)->[f32;16]{let(r,u,f,e)=(self.right(),self.up(),self.forward(),self.eye());[r[0],u[0],-f[0],0.,r[1],u[1],-f[1],0.,r[2],u[2],-f[2],0.,-dot(r,e),-dot(u,e),dot(f,e),1.]}
 pub fn clip(&self)->(f64,f64){let d=len(sub(self.center,self.eye()));let far=(d+self.radius*8.).max(self.dist*3.).max(self.radius*5.); let near=(d-self.radius*1.4).max(far/180000.).min(self.dist*0.1).max(self.radius*0.00003);(near as f64,far as f64)}
}
#[cfg(test)]mod tests{use super::*;#[test]fn navigation(){let mut c=Cam::new();c.bounds([[-2.,-1.,-4.],[4.,2.,5.]]);let e=c.eye();c.look(13.,42.);assert!(len(sub(e,c.eye()))<0.0001);let t=c.target;c.orbit(17.,31.);assert_eq!(t,c.target);let d=c.dist;c.zoom(1.);assert!(c.dist<d);assert!(dot(c.forward(),c.right()).abs()<0.0001);c.fly(1.,0.,0.,false,0.016);assert_ne!(c.target,t);let(n,f)=c.clip();assert!(n>0.&&f>n);}}
