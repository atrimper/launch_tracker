use mission_info::MissionInfo;
use reqwest;
mod parsers;
mod mission_info;

fn main() {
    let response: reqwest::blocking::Response = reqwest::blocking::get("https://ll.thespacedevs.com/2.3.0/launches/upcoming/?search=SpaceX")
        .expect("Failed to fetch the upcoming launches via API!");
    let txt: String = response.text().expect("Response failed!");
    let missions: Vec<MissionInfo> = parsers::parse_launch_json(txt.as_str());
    for mission in missions {
        println!("{}, {}", mission.name, mission.launch_date);
    }
}

