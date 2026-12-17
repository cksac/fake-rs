use fake::faker::address::raw::{CityName, PostCode, StateName, TimeZone};
use fake::faker::phone_number::raw::CellNumber;
use fake::locales::{Data, EN_PK};
use fake::Fake;
use rand::rngs::StdRng;
use rand::SeedableRng;

#[test]
fn city_is_a_real_pakistani_city() {
    let mut rng = StdRng::seed_from_u64(1);
    let cities: Vec<String> = (0..500)
        .map(|_| CityName(EN_PK).fake_with_rng(&mut rng))
        .collect();
    // picked from the city list, never built from people's names
    for city in &cities {
        assert!(!EN_PK::NAME_LAST_NAME.contains(&city.as_str()), "{city}");
        assert!(!EN_PK::NAME_FIRST_NAME.contains(&city.as_str()), "{city}");
    }
    assert!(cities.iter().any(|c| c == "Karachi"));
    assert!(cities.iter().any(|c| c == "Lahore"));
}

#[test]
fn state_is_a_province_or_territory() {
    let mut rng = StdRng::seed_from_u64(2);
    for _ in 0..50 {
        let state: String = StateName(EN_PK).fake_with_rng(&mut rng);
        assert!(EN_PK::ADDRESS_STATE.contains(&state.as_str()), "{state}");
    }
}

#[test]
fn postcode_is_five_digits_without_leading_zero() {
    let mut rng = StdRng::seed_from_u64(3);
    for _ in 0..100 {
        let postcode: String = PostCode(EN_PK).fake_with_rng(&mut rng);
        assert_eq!(postcode.len(), 5, "{postcode}");
        assert!(postcode.chars().all(|c| c.is_ascii_digit()), "{postcode}");
        assert!(!postcode.starts_with('0'), "{postcode}");
    }
}

#[test]
fn cell_number_is_a_pakistani_mobile_number() {
    let mut rng = StdRng::seed_from_u64(4);
    for _ in 0..100 {
        let number: String = CellNumber(EN_PK).fake_with_rng(&mut rng);
        assert_eq!(number.len(), 11, "{number}");
        assert!(number.starts_with("03"), "{number}");
    }
}

#[test]
fn time_zone_is_karachi() {
    let tz: String = TimeZone(EN_PK).fake();
    assert_eq!(tz, "Asia/Karachi");
}
