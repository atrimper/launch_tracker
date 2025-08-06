use crate::mission_info::MissionInfo;
use chrono::DateTime;
use serde_json;

pub fn parse_launch_json(raw: &str) -> Vec<MissionInfo> {
    // parse the input HTML to extract a vector of mission information
    let mut missions: Vec<MissionInfo> = Vec::new();
    let json: serde_json::Value = serde_json::from_str(raw).expect("Failed to deserialize raw data");
    let results = json["results"].as_array().expect("Results is not formatted as a list");
    for result in results {
        let window_start = result["net"].as_str().expect("NET is not valid str");
        missions.push(
            MissionInfo::new(
                result["name"].as_str().expect("Mission name is not valid str"),
                DateTime::parse_from_rfc3339(window_start).expect("Window start was not valid RFC3339")
            )
        );
    }
    return missions;
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;
    use crate::mission_info::MissionInfo;
    use crate::parsers::parse_launch_json;

    #[test]
    fn test_html_parse_one() {
        let json_str = "{\"results\": [{\"name\": \"a cool mission\", \"net\": \"2025-08-06T22:12:18.815Z\"}]}";
        let expected = MissionInfo::new("a cool mission", DateTime::parse_from_rfc3339("2025-08-06T22:12:18.815Z").unwrap());
        let result = parse_launch_json(json_str);
        assert_eq!(1, result.len());
        assert_eq!(expected.name, result[0].name);
        assert_eq!(expected.launch_date, result[0].launch_date);
    }

    #[test]
    fn test_html_parse_two() {
        let json_str = "{\"results\": [{\"name\": \"a cool mission\", \"net\": \"2025-04-01T00:00:00.000Z\"}, {\"name\": \"nothing\", \"net\": \"2025-01-01T00:00:00.000Z\"}]}";
        let expected_first = MissionInfo::new("a cool mission", DateTime::parse_from_rfc3339("2025-04-01T00:00:00.000Z").unwrap());
        let expected_second = MissionInfo::new("nothing", DateTime::parse_from_rfc3339("2025-01-01T00:00:00.000Z").unwrap());
        let result = parse_launch_json(json_str);
        assert_eq!(2, result.len());
        assert_eq!(expected_first.name, result[0].name);
        assert_eq!(expected_first.launch_date, result[0].launch_date);
        assert_eq!(expected_second.name, result[1].name);
        assert_eq!(expected_second.launch_date, result[1].launch_date);
    }
}
