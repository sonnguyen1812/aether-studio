use std::collections::VecDeque;
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
const MC: [[f32; 3]; 3] = [[1.0, 0.32, 0.38], [0.32, 0.88, 0.55], [0.38, 0.62, 1.0]];
const E2: f64 = 0.015;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("magnet_strength", "Magnet Strength", 0.5, 12.0, 0.1, 4.0),
    ParamSpec::range("magnet_radius", "Magnet Radius", 0.2, 1.2, 0.02, 0.7),
    ParamSpec::range("damping", "Damping", 0.0, 1.0, 0.01, 0.12),
    ParamSpec::range("gravity_pull", "Gravity Pull", 0.0, 2.0, 0.02, 0.35),
    ParamSpec::range("initial_x", "Initial X", -1.2, 1.2, 0.01, 0.08),
    ParamSpec::range("initial_y", "Initial Y", -1.2, 1.2, 0.01, 0.0),
    ParamSpec::range("trail_length", "Trail Length", 50.0, 1000.0, 10.0, 320.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::toggle("show_basins", "Show Basins", false),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec{id:"three_magnets",name:"Three Magnets"}, PresetSpec{id:"fractal_basins",name:"Fractal Basins"},
    PresetSpec{id:"two_magnets",name:"Two Magnets"}, PresetSpec{id:"driven_swirl",name:"Driven Swirl"},
    PresetSpec{id:"chaotic_swarm",name:"Chaotic Swarm"},
];
pub struct MagneticPendulumSim {
    w:u32, h:u32, seed:u64, ms:f64, mr:f64, damp:f64, pull:f64, ix:f64, iy:f64, tlen:usize, ts:f64,
    basins_on:bool, two:bool, driven:bool, drag:bool, pos:[f64;2], vel:[f64;2], t:f64, steps:u64,
    trail:VecDeque<[f64;2]>, basins:Vec<u8>,
}
impl MagneticPendulumSim {
    pub const META: SimMeta = SimMeta {
        id:"magnetic_pendulum", name:"Magnetic Pendulum Chaos", category:"Chaos",
        description:"2D magnetic pendulum bob with trails and fractal basin map.",
        equation:"a = -k*pull*r - c*v + sum s*(m_i - r)/(|m_i - r|^2 + eps^2)^(3/2)",
        controls:CONTROLS, presets:PRESETS, default_colormap:"copper",
    };
    pub fn new(w:u32,h:u32,seed:u64)->Self{
        let mut s=Self{w,h,seed,ms:4.0,mr:0.7,damp:0.12,pull:0.35,ix:0.08,iy:0.0,tlen:320,ts:1.0,basins_on:false,
            two:false,driven:false,drag:false,pos:[0.0;2],vel:[0.0;2],t:0.0,steps:0,trail:VecDeque::new(),basins:Vec::new()};
        s.reset(); s
    }
    fn magnets(&self)->Vec<[f64;2]>{
        if self.two{return vec![[0.0,self.mr],[0.0,-self.mr]];}
        (0..3).map(|i|{let a=std::f64::consts::FRAC_PI_2+i as f64*std::f64::consts::TAU/3.0;[self.mr*a.cos(),self.mr*a.sin()]}).collect()
    }
    fn accel(&self,p:[f64;2],v:[f64;2],t:f64)->[f64;2]{
        let(mut ax,mut ay)=(-self.pull*p[0]-self.damp*v[0],-self.pull*p[1]-self.damp*v[1]);
        for m in self.magnets(){let(dx,dy)=(m[0]-p[0],m[1]-p[1]);let d2=dx*dx+dy*dy+E2;let f=self.ms/(d2*d2.sqrt());ax+=f*dx;ay+=f*dy;}
        if self.driven{let s=0.9*(t*1.8).sin();ax+=-p[1]*s;ay+=p[0]*s;}
        [ax,ay]
    }
    fn rk4(&mut self,dt:f64){
        let(p,v,t)=(self.pos,self.vel,self.t);
        let a1=self.accel(p,v,t);
        let(p2,v2)=([p[0]+0.5*dt*v[0],p[1]+0.5*dt*v[1]],[v[0]+0.5*dt*a1[0],v[1]+0.5*dt*a1[1]]);
        let a2=self.accel(p2,v2,t+0.5*dt);
        let(p3,v3)=([p[0]+0.5*dt*v2[0],p[1]+0.5*dt*v2[1]],[v[0]+0.5*dt*a2[0],v[1]+0.5*dt*a2[1]]);
        let a3=self.accel(p3,v3,t+0.5*dt);
        let(p4,v4)=([p[0]+dt*v3[0],p[1]+dt*v3[1]],[v[0]+dt*a3[0],v[1]+dt*a3[1]]);
        let a4=self.accel(p4,v4,t+dt);
        self.pos=[p[0]+dt/6.0*(v[0]+2.0*v2[0]+2.0*v3[0]+v4[0]),p[1]+dt/6.0*(v[1]+2.0*v2[1]+2.0*v3[1]+v4[1])];
        self.vel=[v[0]+dt/6.0*(a1[0]+2.0*a2[0]+2.0*a3[0]+a4[0]),v[1]+dt/6.0*(a1[1]+2.0*a2[1]+2.0*a3[1]+a4[1])];
        self.t+=dt; self.steps+=1;
    }
    fn compute_basins(&mut self){
        let mags=self.magnets(); self.basins.clear();
        for gy in 0..18{for gx in 0..24{
            let mut p=[-1.5+(gx as f64+0.5)*3.0/24.0,-1.125+(gy as f64+0.5)*2.25/18.0]; let mut v=[0.0;2];
            for _ in 0..90{let a=self.accel(p,v,0.0);v=[v[0]+0.02*a[0],v[1]+0.02*a[1]];p=[p[0]+0.02*v[0],p[1]+0.02*v[1]];}
            let idx=mags.iter().enumerate().min_by(|a,b|((a.1[0]-p[0]).powi(2)+(a.1[1]-p[1]).powi(2)).partial_cmp(&((b.1[0]-p[0]).powi(2)+(b.1[1]-p[1]).powi(2))).unwrap()).map(|(i,_)|i).unwrap_or(0);
            self.basins.push(idx as u8);
        }}
    }
    fn nearest(&self)->(usize,f64){
        self.magnets().iter().enumerate().map(|(i,m)|(i,(m[0]-self.pos[0]).hypot(m[1]-self.pos[1]))).min_by(|a,b|a.1.partial_cmp(&b.1).unwrap()).unwrap_or((0,0.0))
    }
    fn to_px(&self,p:[f64;2],w:f32,h:f32)->(f32,f32){let sc=w.min(h)*0.35;(w*0.5+p[0] as f32*sc,h*0.5-p[1] as f32*sc)}
}
impl Simulation for MagneticPendulumSim {
    fn meta(&self)->&'static SimMeta{&Self::META}
    fn resize(&mut self,w:u32,h:u32){self.w=w;self.h=h;}
    fn reset(&mut self){
        self.pos=[self.ix,self.iy]; self.vel=[0.0;2]; self.t=0.0; self.steps=0; self.trail.clear(); self.trail.push_back(self.pos);
        if self.basins_on{self.compute_basins();}else{self.basins.clear();}
    }
    fn step(&mut self,dt:f32){
        let h=(dt as f64)*self.ts; let sub=((h/0.004).ceil() as usize).clamp(1,8); let sdt=h/sub as f64;
        for _ in 0..sub{self.rk4(sdt);self.trail.push_back(self.pos);while self.trail.len()>self.tlen.max(1){self.trail.pop_front();}}
    }
    fn set_param(&mut self,key:&str,val:ParamValue){
        let f=val.as_f64().unwrap_or(0.0);
        match key{
            "magnet_strength"=>self.ms=f,"magnet_radius"=>self.mr=f,"damping"=>self.damp=f,"gravity_pull"=>self.pull=f,
            "initial_x"=>self.ix=f,"initial_y"=>self.iy=f,"trail_length"=>self.tlen=f.round().max(1.0) as usize,
            "time_scale"=>self.ts=f,"seed"=>self.seed=f.max(0.0) as u64,
            "show_basins"=>{self.basins_on=val.as_bool().unwrap_or(f!=0.0);if self.basins_on&&self.basins.len()!=432{self.compute_basins();}},
            _=>{}
        }
    }
    fn param(&self,key:&str)->Option<ParamValue>{
        Some(match key{
            "magnet_strength"=>ParamValue::Float(self.ms),"magnet_radius"=>ParamValue::Float(self.mr),
            "damping"=>ParamValue::Float(self.damp),"gravity_pull"=>ParamValue::Float(self.pull),
            "initial_x"=>ParamValue::Float(self.ix),"initial_y"=>ParamValue::Float(self.iy),
            "trail_length"=>ParamValue::Int(self.tlen as i64),"time_scale"=>ParamValue::Float(self.ts),
            "show_basins"=>ParamValue::Bool(self.basins_on),"seed"=>ParamValue::Int(self.seed as i64),
            _=>return None,
        })
    }
    fn apply_preset(&mut self,id:&str){
        let(ms,mr,damp,pull,ix,iy,tlen,ts,two,driven,basins)=match id{
            "fractal_basins"=>(5.0,0.7,0.02,0.3,0.05,0.02,500,1.0,false,false,true),
            "two_magnets"=>(4.5,0.65,0.14,0.35,0.12,0.0,320,1.0,true,false,false),
            "driven_swirl"=>(3.5,0.75,0.06,0.25,0.3,0.0,400,1.2,false,true,false),
            "chaotic_swarm"=>(6.0,0.7,0.02,0.35,0.01,0.0,600,1.0,false,false,false),
            _=>(4.0,0.7,0.12,0.35,0.08,0.0,320,1.0,false,false,false),
        };
        self.ms=ms;self.mr=mr;self.damp=damp;self.pull=pull;self.ix=ix;self.iy=iy;self.tlen=tlen;self.ts=ts;
        self.two=two;self.driven=driven;self.basins_on=basins;self.reset();
    }
    fn pointer(&mut self,kind:PointerKind,x:f32,y:f32,_buttons:u32){
        let sc=self.w.min(self.h) as f32*0.35;
        let p=[((x-self.w as f32*0.5)/sc) as f64,((self.h as f32*0.5-y)/sc) as f64];
        match kind{
            PointerKind::Down=>{self.drag=true;self.pos=p;self.vel=[0.0;2];self.trail.clear();self.trail.push_back(p);}
            PointerKind::Move if self.drag=>{self.vel=[(p[0]-self.pos[0])*8.0,(p[1]-self.pos[1])*8.0];self.pos=p;}
            PointerKind::Up=>self.drag=false,_=>{}
        }
    }
    fn metrics(&self)->Vec<(String,String)>{
        let sp=self.vel[0].hypot(self.vel[1]);
        let mut en=0.5*sp*sp+0.5*self.pull*(self.pos[0].powi(2)+self.pos[1].powi(2));
        for m in self.magnets(){en-=self.ms/((m[0]-self.pos[0]).powi(2)+(m[1]-self.pos[1]).powi(2)+E2).sqrt();}
        let(i,d)=self.nearest();
        vec![("Speed".into(),format!("{sp:.3}")),("Energy".into(),format!("{en:.3}")),("Nearest Magnet".into(),format!("M{}",i+1)),
            ("Distance".into(),format!("{d:.3}")),("Trail".into(),format!("{}",self.trail.len())),("Steps".into(),format!("{}",self.steps))]
    }
    fn primary_metric(&self)->Option<(String,f64)>{Some(("Speed".into(),self.vel[0].hypot(self.vel[1])))}
    fn render_drawlist(&mut self,dl:&mut DrawList,w:u32,h:u32)->bool{
        let(wf,hf)=(w as f32,h as f32); let sc=wf.min(hf)*0.35;
        if self.basins_on&&self.basins.len()==432{
            for(i,&mi)in self.basins.iter().enumerate(){
                let p=[-1.5+((i%24)as f64+0.5)*3.0/24.0,-1.125+((i/24)as f64+0.5)*2.25/18.0];
                let(px,py)=self.to_px(p,wf,hf); dl.circle(px,py,(sc*0.035).max(2.0),MC[(mi as usize).min(2)],0.28);
            }
        }
        for(i,m)in self.magnets().iter().enumerate(){let(px,py)=self.to_px(*m,wf,hf);dl.circle(px,py,sc*0.09,MC[i.min(2)],0.95);}
        for(a,b)in self.trail.iter().zip(self.trail.iter().skip(1)){let(x1,y1)=self.to_px(*a,wf,hf);let(x2,y2)=self.to_px(*b,wf,hf);dl.line(x1,y1,x2,y2,[0.95,0.82,0.45],0.85);}
        let(bx,by)=self.to_px(self.pos,wf,hf); dl.circle(bx,by,sc*0.045,[1.0,0.96,0.78],1.0);
        true
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn damping_settles_near_magnet(){
        let mut s=MagneticPendulumSim::new(800,600,1337);
        for(k,v)in[("damping",0.45),("initial_x",0.1),("initial_y",0.12)]{s.set_param(k,ParamValue::Float(v));}
        s.reset(); for _ in 0..4000{s.step(0.01);}
        let(_,d)=s.nearest(); assert!(d<0.45&&s.vel[0].hypot(s.vel[1])<0.3,"d={d}");
    }
    #[test]
    fn sensitive_initial_conditions_diverge(){
        let run=|x:f64|{let mut s=MagneticPendulumSim::new(800,600,1337);
            for(k,v)in[("magnet_strength",6.0),("damping",0.02),("initial_x",x),("initial_y",0.02)]{s.set_param(k,ParamValue::Float(v));}
            s.reset(); for _ in 0..2000{s.step(0.005);} (s.pos,s.nearest().0)};
        let((pa,ma),(pb,mb))=(run(0.01),run(0.015));
        assert!((pa[0]-pb[0]).hypot(pa[1]-pb[1])>0.05||ma!=mb,"expected divergence");
    }
    #[test]
    fn render_and_presets_valid(){
        let mut s=MagneticPendulumSim::new(800,600,1337);
        for p in ["three_magnets","fractal_basins","two_magnets","driven_swirl","chaotic_swarm"]{
            s.apply_preset(p); for _ in 0..20{s.step(0.01);}
            let mut dl=DrawList::default(); assert!(s.render_drawlist(&mut dl,800,600));
            assert!(!dl.segments.is_empty()&&dl.segments.len()%8==0&&dl.segments.iter().all(|v|v.is_finite()));
            assert!(dl.circles.len()>=7&&dl.circles.len()%7==0&&dl.circles.iter().all(|v|v.is_finite()));
            if p=="fractal_basins"{assert!(dl.circles.len()/7>=432);}
            assert!(!s.metrics().is_empty());
        }
    }
}
