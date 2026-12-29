/// A member's public profile: display name, bio and the member's avatar.
pub struct Profile {
    pub member_id: String,
    pub display_name: String,
    pub bio: String,
    pub avatar_key: Option<String>,
}

impl Profile {
    pub fn new(member_id: &str, display_name: &str) -> Self {
        Profile { member_id: member_id.into(), display_name: display_name.into(), bio: String::new(), avatar_key: None }
    }

    pub fn rename(&mut self, display_name: &str) {
        self.display_name = display_name.trim().to_string();
    }

    pub fn has_avatar(&self) -> bool {
        self.avatar_key.is_some()
    }
}
