/// Member preferences: newsletter opt-in, favourite categories, preferred language.
pub struct Preferences {
    pub member_id: String,
    pub newsletter_opt_in: bool,
    pub favourite_categories: Vec<String>,
    pub preferred_language: String,
}

impl Preferences {
    pub fn follow_category(&mut self, category: &str) {
        if !self.favourite_categories.iter().any(|c| c == category) {
            self.favourite_categories.push(category.to_string());
        }
    }

    pub fn unsubscribe_newsletter(&mut self) {
        self.newsletter_opt_in = false;
    }
}
