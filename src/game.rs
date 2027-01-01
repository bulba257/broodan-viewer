//! Brudan Flight. Physics uses screen-height units and never touches scene/model data.
//! All state is local to one viewer. No textures, meshes or RNG dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Ready, Playing, Dead }

#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    pub x: f32,
    pub gap_y: f32,
    pub half_gap: f32,
    pub width: f32,
    pub scored: bool,
}

pub struct Game {
    pub aspect: f32,
    pub y: f32,
    pub velocity: f32,
    pub score: u32,
    pub best: u32,
    pub status: Status,
    pub obstacles: Vec<Obstacle>,
    seed: u32,
    debt: f64,
}

const RADIUS: f32 = 0.11;
const STEP: f64 = 1.0 / 120.0;
const FIRST_GATE: f32 = 1.14;
const SPACING: f32 = 1.16;
const GRAVITY: f32 = 3.35;
const BOOST: f32 = 1.30;

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            aspect: 16.0/9.0, y: 0.0, velocity: 0.0, score: 0, best: 0,
            status: Status::Ready, obstacles: Vec::with_capacity(8),
            seed: 0xb707_d431, debt: 0.0,
        };
        game.restart();
        game
    }

    pub fn player_x(&self) -> f32 { -self.aspect.min(1.9) * 0.43 }
    pub fn player_radius(&self) -> f32 { RADIUS }

    pub fn resize(&mut self, aspect: f32) {
        if !aspect.is_finite() || aspect <= 0.0 { return; }
        let aspect = aspect.clamp(0.05, 24.0);
        if (aspect-self.aspect).abs() < 0.00001 { return; }
        let old_x = self.player_x();
        self.aspect = aspect;
        let shift = self.player_x() - old_x;
        // Preserve time to every existing gate, even when dragging a window edge.
        for g in &mut self.obstacles { g.x += shift; }
        self.fill();
    }

    pub fn restart(&mut self) {
        self.y=0.0;
        self.velocity=0.0;
        self.score=0;
        self.debt=0.0;
        self.status=Status::Ready;
        self.obstacles.clear();
        self.fill();
    }

    pub fn flap(&mut self) {
        if self.status == Status::Dead { self.restart(); }
        self.status=Status::Playing;
        self.velocity=BOOST;
    }

    fn fill(&mut self) {
        loop {
            let x=self.obstacles.last().map_or(self.player_x()+FIRST_GATE, |g| g.x+SPACING);
            if !self.obstacles.is_empty() && x > self.aspect+SPACING { break; }
            let gap_y = if let Some(previous)=self.obstacles.last() {
                let mut s=self.seed;
                s ^= s << 13; s ^= s >> 17; s ^= s << 5; self.seed=s;
                let t=(s >> 8) as f32/16777215.0;
                (previous.gap_y+(2.0*t-1.0)*0.38).clamp(-0.43,0.43)
            } else {0.0};
            let half_gap = (0.405 - self.score.min(20) as f32 * 0.0025).max(0.355);
            self.obstacles.push(Obstacle {x, gap_y, half_gap, width:0.148, scored:false});
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if self.status!=Status::Playing || !dt.is_finite() || dt<=0.0 { return; }
        // Brief stalls should not teleport the avatar through a gate.
        self.debt += f64::from(dt.min(0.10));
        while self.debt+1e-10 >= STEP && self.status==Status::Playing {
            self.debt=(self.debt-STEP).max(0.0);
            self.step(STEP as f32);
        }
    }

    fn step(&mut self, dt: f32) {
        let px=self.player_x();
        self.velocity=(self.velocity-GRAVITY*dt).max(-2.5);
        self.y+=self.velocity*dt;
        let travel=(0.72+self.score.min(24) as f32*0.0075)*dt;
        for g in &mut self.obstacles {g.x-=travel;}
        if self.y.abs()+RADIUS >= 1.0 {
            self.y=self.y.clamp(-1.0+RADIUS,1.0-RADIUS);
            self.status=Status::Dead;
            return;
        }
        for g in &mut self.obstacles {
            let dx=((px-g.x).abs()-g.width*0.5).max(0.0);
            let dy=(g.half_gap-(self.y-g.gap_y).abs()).max(0.0);
            // Circle vs both solid rectangles (not a large rectangular hitbox).
            if dx*dx+dy*dy <= RADIUS*RADIUS {
                self.status=Status::Dead;
                return;
            }
            if !g.scored && g.x+g.width*0.5 < px-RADIUS {
                g.scored=true;
                self.score=self.score.saturating_add(1);
                self.best=self.best.max(self.score);
            }
        }
        let left=-self.aspect-0.24;
        self.obstacles.retain(|g| g.x>=left);
        self.fill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ready_loss_restart() {
        let mut g=Game::new();
        let x=g.obstacles[0].x;
        g.tick(10.0);
        assert_eq!(g.status,Status::Ready);
        assert_eq!(g.obstacles[0].x,x);
        g.flap(); g.tick(1.0/60.0);
        assert!(g.y>0.0);
        for _ in 0..240 {g.tick(1.0/60.0);}
        assert_eq!(g.status,Status::Dead);
        g.flap();
        assert_eq!((g.status,g.y,g.score),(Status::Playing,0.0,0));
        g.restart(); assert_eq!(g.status,Status::Ready);
    }
    #[test] fn frame_rate_and_pause() {
        let (mut a,mut b)=(Game::new(),Game::new());
        a.flap(); b.flap();
        for _ in 0..30 {a.tick(1.0/60.0);}
        for _ in 0..15 {b.tick(1.0/30.0);}
        assert_eq!((a.y,a.velocity),(b.y,b.velocity));
        a.tick(20.0); b.tick(0.1);
        a.tick(f32::NAN); a.tick(-1.0);
        assert_eq!((a.y,a.velocity),(b.y,b.velocity));
    }
    #[test] fn resize_preserves_encounter_and_gate_collision() {
        let mut g=Game::new();
        let start=g.obstacles[0].x-g.player_x();
        g.resize(0.6);
        assert!((start-(g.obstacles[0].x-g.player_x())).abs()<1e-6);
        g.resize(f32::NAN); assert_eq!(g.aspect,0.6);
        g.flap();
        g.obstacles[0].x=g.player_x();
        g.y=g.obstacles[0].gap_y+g.obstacles[0].half_gap-g.player_radius()*0.5;
        g.tick(1.0/120.0);
        assert_eq!(g.status,Status::Dead);
        assert_eq!(g.score,0);
    }
    #[test] fn fly_twenty_gates_and_restart_with_record() {
        let mut g=Game::new();
        g.flap();
        for _ in 0..4800 {
            let px=g.player_x();
            let center=g.obstacles.iter().find(|o| o.x+o.width*0.5>=px-g.player_radius()).unwrap().gap_y;
            if g.y<center-0.13 && g.velocity<0.0 {g.flap();}
            g.tick(1.0/120.0);
            assert_eq!(g.status,Status::Playing,"lost at {}",g.score);
            assert!(g.obstacles.len()<10);
            if g.score==20 {break;}
        }
        assert_eq!((g.score,g.best),(20,20));
        for _ in 0..240 {g.tick(1.0/60.0);}
        assert_eq!(g.status,Status::Dead);
        g.flap();
        assert_eq!((g.score,g.best,g.status),(0,20,Status::Playing));
    }
}
