use chrono::{DateTime, FixedOffset};

pub struct MissionInfo {
    pub name: String,
    pub launch_date: DateTime<FixedOffset>,
}

impl MissionInfo {
    pub fn new(name: &str, launch_date: DateTime<FixedOffset>) -> Self {
        return MissionInfo{name: name.to_string(), launch_date: launch_date}
    }
}

impl Clone for MissionInfo {
    fn clone(&self) -> Self {
        MissionInfo { name: self.name.clone(), launch_date: self.launch_date.clone() }
    }
}