pub struct Config {
    pub screen_width: u32,
    pub screen_height: u32,
    pub fps: u32,
    pub falling_speed: f32,
    pub frame_fps_inv: f32,
    pub zigzag_amp: f32,
    pub zigzag_freq: f32,
    pub hitbox_radius: f32,
    pub speed_max: f32,
    pub speed_min: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fps: 60,
            screen_width: 800,
            screen_height: 600,
            hitbox_radius: 20.0,
            speed_min: 100.0,
            speed_max: 200.0,
            falling_speed: 400.0,
            frame_fps_inv: 1.0 / 8.0,
            zigzag_amp: 500.0,
            zigzag_freq: 6.0,
        }
    }
}