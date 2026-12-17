use rand::seq::IndexedRandom;
use rand::RngExt;

use crate::{
    faker::{address::raw::CityName, impls::address::CityNameGenFn},
    locales::Data,
};

/// Pakistan (English).
#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub struct EN_PK;

impl Data for EN_PK {
    const NAME_FIRST_NAME: &'static [&'static str] = &[
        "Aiza", "Alishba", "Amina", "Amna", "Anaya", "Anum", "Areeba", "Asma", "Ayesha", "Bushra",
        "Eman", "Faiza", "Farah", "Fatima", "Fozia", "Hafsa", "Hareem", "Hina", "Hira", "Huma",
        "Iqra", "Javeria", "Khadija", "Kinza", "Kiran", "Laiba", "Lubna", "Madiha", "Maham",
        "Mahnoor", "Maryam", "Mehwish", "Minahil", "Momina", "Nadia", "Naila", "Nazia", "Nida",
        "Noor", "Rabia", "Rida", "Rimsha", "Rubina", "Saba", "Sadia", "Saima", "Samina", "Sana",
        "Shabana", "Shazia", "Sidra", "Sobia", "Tahira", "Uzma", "Wajiha", "Zainab", "Zara",
        "Zoya",
    ];

    const NAME_LAST_NAME: &'static [&'static str] = &[
        "Abbasi",
        "Achakzai",
        "Afridi",
        "Ahmed",
        "Ali",
        "Ansari",
        "Awan",
        "Baig",
        "Bajwa",
        "Baloch",
        "Bhatti",
        "Bhutto",
        "Bugti",
        "Bukhari",
        "Butt",
        "Chaudhry",
        "Cheema",
        "Durrani",
        "Farooqui",
        "Gillani",
        "Gondal",
        "Hashmi",
        "Hayat",
        "Hussain",
        "Iqbal",
        "Jafri",
        "Janjua",
        "Jatoi",
        "Junejo",
        "Kakar",
        "Kayani",
        "Kazmi",
        "Khan",
        "Khattak",
        "Khosa",
        "Leghari",
        "Lodhi",
        "Magsi",
        "Mahar",
        "Malik",
        "Marwat",
        "Mazari",
        "Memon",
        "Mengal",
        "Minhas",
        "Mirza",
        "Mughal",
        "Naqvi",
        "Niazi",
        "Paracha",
        "Pirzada",
        "Qureshi",
        "Rajput",
        "Rana",
        "Raza",
        "Rizvi",
        "Sandhu",
        "Sethi",
        "Shah",
        "Shaikh",
        "Siddiqui",
        "Soomro",
        "Talpur",
        "Tarar",
        "Tareen",
        "Usmani",
        "Warraich",
        "Yousafzai",
        "Zaidi",
    ];

    const NAME_TITLE: &'static [&'static str] = &["Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "Engr."];

    const ADDRESS_STATE: &'static [&'static str] = &[
        "Azad Jammu and Kashmir",
        "Balochistan",
        "Gilgit-Baltistan",
        "Islamabad Capital Territory",
        "Khyber Pakhtunkhwa",
        "Punjab",
        "Sindh",
    ];

    const ADDRESS_STATE_ABBR: &'static [&'static str] = &["JK", "BA", "GB", "IS", "KP", "PB", "SD"];

    const ADDRESS_STREET_SUFFIX: &'static [&'static str] =
        &["Avenue", "Bazaar", "Boulevard", "Lane", "Road", "Street"];

    const ADDRESS_SECONDARY_ADDR_TYPE: &'static [&'static str] = &["Flat", "Floor", "Office"];

    const ADDRESS_TIME_ZONE: &'static [&'static str] = &["Asia/Karachi"];

    const ADDRESS_BUILDING_NUMBER_FORMATS: &'static [&'static str] = &["#", "##", "###"];

    const ADDRESS_ZIP_FORMATS: &'static [&'static str] = &[
        "1####", "2####", "3####", "4####", "5####", "6####", "7####", "8####", "9####",
    ];

    const ADDRESS_POSTCODE_FORMATS: &'static [&'static str] = &[
        "1####", "2####", "3####", "4####", "5####", "6####", "7####", "8####", "9####",
    ];

    const COMPANY_SUFFIX: &'static [&'static str] = &[
        "Brothers",
        "Enterprises",
        "Industries",
        "Limited",
        "Pvt Ltd",
        "SMC-Pvt Ltd",
        "Traders",
        "and Sons",
    ];

    const INTERNET_FREE_EMAIL_PROVIDER: &'static [&'static str] =
        &["gmail.com", "yahoo.com", "hotmail.com", "outlook.com"];

    const INTERNET_DOMAIN_SUFFIX: &'static [&'static str] = &[
        "pk", "com.pk", "net.pk", "org.pk", "edu.pk", "com", "net", "org",
    ];

    const PHONE_NUMBER_FORMATS: &'static [&'static str] = &[
        "021-3#######",
        "041-2######",
        "041-3######",
        "041-4######",
        "041-5######",
        "041-6######",
        "041-7######",
        "041-8######",
        "041-9######",
        "042-3#######",
        "051-2######",
        "051-3######",
        "051-4######",
        "051-5######",
        "051-6######",
        "051-7######",
        "051-8######",
        "051-9######",
    ];

    const PHONE_CELL_NUMBER_FORMATS: &'static [&'static str] = &[
        "030########",
        "031########",
        "032########",
        "033########",
        "034########",
    ];
}

/// Real Pakistani cities, rather than names built from people's names.
const CITIES: &[&str] = &[
    "Abbottabad",
    "Ahmedpur East",
    "Attock",
    "Bahawalnagar",
    "Bahawalpur",
    "Bannu",
    "Burewala",
    "Chakwal",
    "Chaman",
    "Chiniot",
    "Dadu",
    "Daska",
    "Dera Ghazi Khan",
    "Dera Ismail Khan",
    "Faisalabad",
    "Gilgit",
    "Gojra",
    "Gujranwala",
    "Gujrat",
    "Gwadar",
    "Hafizabad",
    "Hyderabad",
    "Islamabad",
    "Jacobabad",
    "Jhang",
    "Jhelum",
    "Kamoke",
    "Karachi",
    "Kasur",
    "Khairpur",
    "Khanewal",
    "Khuzdar",
    "Kohat",
    "Lahore",
    "Larkana",
    "Mandi Bahauddin",
    "Mardan",
    "Mingora",
    "Mirpur",
    "Mirpur Khas",
    "Multan",
    "Muridke",
    "Muzaffarabad",
    "Muzaffargarh",
    "Nawabshah",
    "Okara",
    "Pakpattan",
    "Peshawar",
    "Quetta",
    "Rahim Yar Khan",
    "Rawalpindi",
    "Sadiqabad",
    "Sahiwal",
    "Sargodha",
    "Sheikhupura",
    "Sialkot",
    "Skardu",
    "Sukkur",
    "Swabi",
    "Turbat",
    "Vehari",
    "Wah Cantonment",
];

impl CityNameGenFn for EN_PK {
    fn gen<R: RngExt + ?Sized>(_: &CityName<Self>, rng: &mut R) -> String {
        (*CITIES.choose(rng).unwrap()).into()
    }
}
