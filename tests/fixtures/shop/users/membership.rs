/// Membership tiers: a member earns loyalty points and moves between tiers.
pub enum Tier { Bronze, Silver, Gold }

pub struct Membership {
    pub member_id: String,
    pub tier: Tier,
    pub loyalty_points: u32,
}

impl Membership {
    pub fn earn_points(&mut self, points: u32) {
        self.loyalty_points += points;
        self.tier = match self.loyalty_points {
            0..=999 => Tier::Bronze,
            1000..=4999 => Tier::Silver,
            _ => Tier::Gold,
        };
    }

    pub fn member_discount(&self) -> f64 {
        match self.tier { Tier::Bronze => 0.0, Tier::Silver => 5.0, Tier::Gold => 10.0 }
    }
}
