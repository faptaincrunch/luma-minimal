//! Bundled translations.
use serde::{Deserialize, Deserializer, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};
use time::OffsetDateTime;

type Messages = BTreeMap<String, BTreeMap<String, String>>;
fn messages() -> &'static Messages {
    static CATALOG: OnceLock<Messages> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_slice(&crate::bundle::translations())
            .expect("Bundled translations must be valid")
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    De,
    Es,
    Pt,
    It,
    Ru,
    Pl,
    Fr,
    Vi,
    Nl,
    Sv,
    Tr,
    Cs,
    Ca,
    Hu,
    El,
    Bg,
    Uk,
    He,
}
impl Language {
    pub const ALL: [Self; 19] = [
        Self::Ca,
        Self::De,
        Self::En,
        Self::Es,
        Self::Fr,
        Self::It,
        Self::Hu,
        Self::Nl,
        Self::Pl,
        Self::Pt,
        Self::Sv,
        Self::Vi,
        Self::Tr,
        Self::Cs,
        Self::El,
        Self::Bg,
        Self::Ru,
        Self::Uk,
        Self::He,
    ];
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::De => "de",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::It => "it",
            Self::Ru => "ru",
            Self::Pl => "pl",
            Self::Fr => "fr",
            Self::Vi => "vi",
            Self::Nl => "nl",
            Self::Sv => "sv",
            Self::Tr => "tr",
            Self::Cs => "cs",
            Self::Ca => "ca",
            Self::Hu => "hu",
            Self::El => "el",
            Self::Bg => "bg",
            Self::Uk => "uk",
            Self::He => "he",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Pt => "Português (Brasil)",
            Self::It => "Italiano",
            Self::Ru => "Русский",
            Self::Pl => "Polski",
            Self::Fr => "Français",
            Self::Vi => "Tiếng Việt",
            Self::Nl => "Nederlands",
            Self::Sv => "Svenska",
            Self::Tr => "Türkçe",
            Self::Cs => "Čeština",
            Self::Ca => "Català",
            Self::Hu => "Magyar",
            Self::El => "Ελληνικά",
            Self::Bg => "Български",
            Self::Uk => "Українська",
            Self::He => "עברית",
        }
    }
    /// Languages whose interface is laid out right to left.
    pub fn is_rtl(self) -> bool {
        self == Self::He
    }
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|language| *language == self)
            .unwrap()
    }
    pub fn geocoding_code(self) -> &'static str {
        self.code()
    }
    pub fn t(self, key: &str) -> &str {
        messages()
            .get(key)
            .and_then(|entry| entry.get(self.code()).or_else(|| entry.get("en")))
            .map(String::as_str)
            .unwrap_or(key)
    }
    pub fn format(self, key: &str, values: &[(&str, &str)]) -> String {
        let mut value = self.t(key).to_owned();
        for (name, replacement) in values {
            value = value.replace(&format!("{{{name}}}"), replacement);
        }
        value
    }
    /// All-caps Greek drops the tonos but retains dialytika, including ΐ and ΰ.
    /// Meant for dates and short labels: it keeps no accent on the word «ή» and adds no
    /// dialytika where a dropped tonos separated two vowels (ρολόι).
    pub fn uppercase(self, text: &str) -> String {
        match self {
            Self::Tr => text.replace('i', "İ").to_uppercase(),
            Self::El => text
                .chars()
                .filter_map(|c| {
                    Some(match c {
                        'ά' | 'Ά' => 'Α',
                        'έ' | 'Έ' => 'Ε',
                        'ή' | 'Ή' => 'Η',
                        'ί' | 'Ί' => 'Ι',
                        'ό' | 'Ό' => 'Ο',
                        'ύ' | 'Ύ' => 'Υ',
                        'ώ' | 'Ώ' => 'Ω',
                        'ΐ' => 'Ϊ',
                        'ΰ' => 'Ϋ',
                        '\u{301}' | '\u{341}' => return None,
                        '\u{344}' => '\u{308}',
                        c => c,
                    })
                })
                .flat_map(char::to_uppercase)
                .collect(),
            _ => text.to_uppercase(),
        }
    }
    pub fn date(self, now: OffsetDateTime) -> String {
        let weekday = now.weekday().number_days_from_monday() as usize;
        let month = now.month() as usize - 1;
        match self {
            Self::En => format!(
                "{}, {} {}",
                [
                    "Monday",
                    "Tuesday",
                    "Wednesday",
                    "Thursday",
                    "Friday",
                    "Saturday",
                    "Sunday"
                ][weekday],
                [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December"
                ][month],
                now.day()
            )
            .to_string(),
            Self::Hu => format!(
                "{}. {} {}., {}",
                now.year(),
                [
                    "január",
                    "február",
                    "március",
                    "április",
                    "május",
                    "június",
                    "július",
                    "augusztus",
                    "szeptember",
                    "október",
                    "november",
                    "december"
                ][month],
                now.day(),
                [
                    "hétfő",
                    "kedd",
                    "szerda",
                    "csütörtök",
                    "péntek",
                    "szombat",
                    "vasárnap"
                ][weekday]
            )
            .to_string(),
            Self::De => format!(
                "{}, {}. {}",
                [
                    "Montag",
                    "Dienstag",
                    "Mittwoch",
                    "Donnerstag",
                    "Freitag",
                    "Samstag",
                    "Sonntag"
                ][weekday],
                now.day(),
                [
                    "Januar",
                    "Februar",
                    "März",
                    "April",
                    "Mai",
                    "Juni",
                    "Juli",
                    "August",
                    "September",
                    "Oktober",
                    "November",
                    "Dezember"
                ][month]
            )
            .to_string(),
            Self::Es => format!(
                "{}, {} de {}",
                [
                    "lunes",
                    "martes",
                    "miércoles",
                    "jueves",
                    "viernes",
                    "sábado",
                    "domingo"
                ][weekday],
                now.day(),
                [
                    "enero",
                    "febrero",
                    "marzo",
                    "abril",
                    "mayo",
                    "junio",
                    "julio",
                    "agosto",
                    "septiembre",
                    "octubre",
                    "noviembre",
                    "diciembre"
                ][month]
            )
            .to_string(),
            Self::Pt => format!(
                "{}, {} de {}",
                [
                    "segunda-feira",
                    "terça-feira",
                    "quarta-feira",
                    "quinta-feira",
                    "sexta-feira",
                    "sábado",
                    "domingo"
                ][weekday],
                now.day(),
                [
                    "janeiro",
                    "fevereiro",
                    "março",
                    "abril",
                    "maio",
                    "junho",
                    "julho",
                    "agosto",
                    "setembro",
                    "outubro",
                    "novembro",
                    "dezembro"
                ][month]
            )
            .to_string(),
            Self::It => format!(
                "{} {} {}",
                [
                    "lunedì",
                    "martedì",
                    "mercoledì",
                    "giovedì",
                    "venerdì",
                    "sabato",
                    "domenica"
                ][weekday],
                now.day(),
                [
                    "gennaio",
                    "febbraio",
                    "marzo",
                    "aprile",
                    "maggio",
                    "giugno",
                    "luglio",
                    "agosto",
                    "settembre",
                    "ottobre",
                    "novembre",
                    "dicembre"
                ][month]
            )
            .to_string(),
            Self::He => format!(
                "יום {}, {} ב{}",
                ["שני", "שלישי", "רביעי", "חמישי", "שישי", "שבת", "ראשון"][weekday],
                now.day(),
                [
                    "ינואר",
                    "פברואר",
                    "מרץ",
                    "אפריל",
                    "מאי",
                    "יוני",
                    "יולי",
                    "אוגוסט",
                    "ספטמבר",
                    "אוקטובר",
                    "נובמבר",
                    "דצמבר"
                ][month]
            ),
            Self::Ru => format!(
                "{}, {} {}",
                [
                    "понедельник",
                    "вторник",
                    "среда",
                    "четверг",
                    "пятница",
                    "суббота",
                    "воскресенье"
                ][weekday],
                now.day(),
                [
                    "января",
                    "февраля",
                    "марта",
                    "апреля",
                    "мая",
                    "июня",
                    "июля",
                    "августа",
                    "сентября",
                    "октября",
                    "ноября",
                    "декабря"
                ][month]
            )
            .to_string(),
            Self::Uk => format!(
                "{}, {} {}",
                [
                    "понеділок",
                    "вівторок",
                    "середа",
                    "четвер",
                    "п’ятниця",
                    "субота",
                    "неділя"
                ][weekday],
                now.day(),
                [
                    "січня",
                    "лютого",
                    "березня",
                    "квітня",
                    "травня",
                    "червня",
                    "липня",
                    "серпня",
                    "вересня",
                    "жовтня",
                    "листопада",
                    "грудня"
                ][month]
            )
            .to_string(),
            Self::Pl => format!(
                "{}, {} {}",
                [
                    "poniedziałek",
                    "wtorek",
                    "środa",
                    "czwartek",
                    "piątek",
                    "sobota",
                    "niedziela"
                ][weekday],
                now.day(),
                [
                    "stycznia",
                    "lutego",
                    "marca",
                    "kwietnia",
                    "maja",
                    "czerwca",
                    "lipca",
                    "sierpnia",
                    "września",
                    "października",
                    "listopada",
                    "grudnia"
                ][month]
            )
            .to_string(),
            Self::Fr => format!(
                "{} {} {}",
                [
                    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"
                ][weekday],
                match now.day() {
                    1 => "1er".to_owned(),
                    day => day.to_string(),
                },
                [
                    "janvier",
                    "février",
                    "mars",
                    "avril",
                    "mai",
                    "juin",
                    "juillet",
                    "août",
                    "septembre",
                    "octobre",
                    "novembre",
                    "décembre"
                ][month]
            )
            .to_string(),
            Self::Vi => format!(
                "{}, {} {}",
                [
                    "thứ hai",
                    "thứ ba",
                    "thứ tư",
                    "thứ năm",
                    "thứ sáu",
                    "thứ bảy",
                    "chủ nhật"
                ][weekday],
                now.day(),
                [
                    "tháng 1",
                    "tháng 2",
                    "tháng 3",
                    "tháng 4",
                    "tháng 5",
                    "tháng 6",
                    "tháng 7",
                    "tháng 8",
                    "tháng 9",
                    "tháng 10",
                    "tháng 11",
                    "tháng 12"
                ][month]
            )
            .to_string(),
            Self::Nl => format!(
                "{} {} {}",
                [
                    "maandag",
                    "dinsdag",
                    "woensdag",
                    "donderdag",
                    "vrijdag",
                    "zaterdag",
                    "zondag"
                ][weekday],
                now.day(),
                [
                    "januari",
                    "februari",
                    "maart",
                    "april",
                    "mei",
                    "juni",
                    "juli",
                    "augustus",
                    "september",
                    "oktober",
                    "november",
                    "december"
                ][month]
            )
            .to_string(),
            // Turkish distinguishes dotted İ from dotless I, even in all-caps dates.
            Self::Tr => format!(
                "{} {} {}",
                now.day(),
                [
                    "OCAK", "ŞUBAT", "MART", "NİSAN", "MAYIS", "HAZİRAN", "TEMMUZ", "AĞUSTOS",
                    "EYLÜL", "EKİM", "KASIM", "ARALIK"
                ][month],
                [
                    "PAZARTESİ",
                    "SALI",
                    "ÇARŞAMBA",
                    "PERŞEMBE",
                    "CUMA",
                    "CUMARTESİ",
                    "PAZAR"
                ][weekday]
            ),
            Self::Sv => format!(
                "{} {} {}",
                [
                    "måndag", "tisdag", "onsdag", "torsdag", "fredag", "lördag", "söndag"
                ][weekday],
                now.day(),
                [
                    "januari",
                    "februari",
                    "mars",
                    "april",
                    "maj",
                    "juni",
                    "juli",
                    "augusti",
                    "september",
                    "oktober",
                    "november",
                    "december"
                ][month]
            )
            .to_string(),
            Self::Cs => format!(
                "{} {}. {}",
                [
                    "pondělí",
                    "úterý",
                    "středa",
                    "čtvrtek",
                    "pátek",
                    "sobota",
                    "neděle"
                ][weekday],
                now.day(),
                [
                    "ledna",
                    "února",
                    "března",
                    "dubna",
                    "května",
                    "června",
                    "července",
                    "srpna",
                    "září",
                    "října",
                    "listopadu",
                    "prosince"
                ][month]
            )
            .to_uppercase(),
            Self::Ca => format!(
                "{}, {} {}",
                [
                    "dilluns",
                    "dimarts",
                    "dimecres",
                    "dijous",
                    "divendres",
                    "dissabte",
                    "diumenge"
                ][weekday],
                now.day(),
                [
                    "de gener",
                    "de febrer",
                    "de març",
                    "d’abril",
                    "de maig",
                    "de juny",
                    "de juliol",
                    "d’agost",
                    "de setembre",
                    "d’octubre",
                    "de novembre",
                    "de desembre"
                ][month]
            )
            .to_uppercase(),
            Self::El => self.uppercase(&format!(
                "{} {} {}",
                [
                    "Δευτέρα",
                    "Τρίτη",
                    "Τετάρτη",
                    "Πέμπτη",
                    "Παρασκευή",
                    "Σάββατο",
                    "Κυριακή"
                ][weekday],
                now.day(),
                [
                    "Ιανουαρίου",
                    "Φεβρουαρίου",
                    "Μαρτίου",
                    "Απριλίου",
                    "Μαΐου",
                    "Ιουνίου",
                    "Ιουλίου",
                    "Αυγούστου",
                    "Σεπτεμβρίου",
                    "Οκτωβρίου",
                    "Νοεμβρίου",
                    "Δεκεμβρίου"
                ][month]
            )),
            Self::Bg => format!(
                "{}, {} {}",
                [
                    "понеделник",
                    "вторник",
                    "сряда",
                    "четвъртък",
                    "петък",
                    "събота",
                    "неделя"
                ][weekday],
                now.day(),
                [
                    "януари",
                    "февруари",
                    "март",
                    "април",
                    "май",
                    "юни",
                    "юли",
                    "август",
                    "септември",
                    "октомври",
                    "ноември",
                    "декември"
                ][month]
            )
            .to_uppercase(),
        }
    }
    /// Compact switcher date, in local calendar order and without the year.
    pub fn short_date(self, now: OffsetDateTime) -> String {
        let weekday = now.weekday().number_days_from_monday() as usize;
        let day = now.day();
        let month = now.month() as u8;
        // CLDR short forms (weekday: short, day: numeric, month: short). Many
        // abbreviations and their punctuation aren't prefixes of the full names.
        let weekday = match self {
            Self::En => ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            Self::De => ["Mo.", "Di.", "Mi.", "Do.", "Fr.", "Sa.", "So."],
            Self::Es => ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"],
            Self::Pt => ["seg.", "ter.", "qua.", "qui.", "sex.", "sáb.", "dom."],
            Self::It => ["lun", "mar", "mer", "gio", "ven", "sab", "dom"],
            Self::Ru => ["пн", "вт", "ср", "чт", "пт", "сб", "вс"],
            Self::Pl => ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."],
            Self::Fr => ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
            Self::Vi => ["Thứ 2", "Thứ 3", "Thứ 4", "Thứ 5", "Thứ 6", "Thứ 7", "CN"],
            Self::Nl => ["ma", "di", "wo", "do", "vr", "za", "zo"],
            Self::Sv => ["mån", "tis", "ons", "tors", "fre", "lör", "sön"],
            Self::Tr => ["Pzt", "Sal", "Çar", "Per", "Cum", "Cmt", "Paz"],
            Self::Cs => ["po", "út", "st", "čt", "pá", "so", "ne"],
            Self::Ca => ["dl.", "dt.", "dc.", "dj.", "dv.", "ds.", "dg."],
            Self::Hu => ["H", "K", "Sze", "Cs", "P", "Szo", "V"],
            Self::El => ["Δευ", "Τρί", "Τετ", "Πέμ", "Παρ", "Σάβ", "Κυρ"],
            Self::Bg | Self::Uk => ["пн", "вт", "ср", "чт", "пт", "сб", "нд"],
            Self::He => [
                "יום ב׳",
                "יום ג׳",
                "יום ד׳",
                "יום ה׳",
                "יום ו׳",
                "שבת",
                "יום א׳",
            ],
        }[weekday];
        match self {
            Self::Vi => return format!("{weekday}, {day} thg {month}"),
            Self::Cs => return format!("{weekday} {day}. {month}."),
            Self::Bg => return format!("{weekday}, {day}.{month:02}"),
            _ => {}
        }
        let month = self.short_month(now.month());
        match self {
            Self::En => format!("{weekday}, {month} {day}"),
            Self::De => format!("{weekday}, {day}. {month}"),
            Self::Pt => format!("{weekday}, {day} de {month}"),
            Self::Fr if day == 1 => format!("{weekday} 1er {month}"),
            Self::El | Self::Fr | Self::It | Self::Nl | Self::Sv => {
                format!("{weekday} {day} {month}")
            }
            Self::Hu => format!("{month} {day}., {weekday}"),
            Self::Tr => format!("{day} {month} {weekday}"),
            Self::He => format!("{weekday}, {day} ב{month}"),
            _ => format!("{weekday}, {day} {month}"),
        }
    }

    pub fn short_month(self, month: time::Month) -> &'static str {
        let names = match self {
            Self::En => [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
            Self::De => [
                "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.",
                "Nov.", "Dez.",
            ],
            Self::Es => [
                "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
            ],
            Self::Pt => [
                "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.",
                "nov.", "dez.",
            ],
            Self::It => [
                "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
            ],
            Self::Ru => [
                "янв.",
                "февр.",
                "мар.",
                "апр.",
                "мая",
                "июн.",
                "июл.",
                "авг.",
                "сент.",
                "окт.",
                "нояб.",
                "дек.",
            ],
            Self::Pl => [
                "sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru",
            ],
            Self::Fr => [
                "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
                "nov.", "déc.",
            ],
            Self::Vi => [
                "Th1", "Th2", "Th3", "Th4", "Th5", "Th6", "Th7", "Th8", "Th9", "Th10", "Th11",
                "Th12",
            ],
            Self::Nl => [
                "jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec",
            ],
            Self::Sv => [
                "jan.", "feb.", "mars", "apr.", "maj", "juni", "juli", "aug.", "sep.", "okt.",
                "nov.", "dec.",
            ],
            Self::Tr => [
                "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
            ],
            Self::Cs | Self::Bg => [
                "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
            ],
            Self::Ca => [
                "de gen.", "de febr.", "de març", "d’abr.", "de maig", "de juny", "de jul.",
                "d’ag.", "de set.", "d’oct.", "de nov.", "de des.",
            ],
            Self::Hu => [
                "jan.", "febr.", "márc.", "ápr.", "máj.", "jún.", "júl.", "aug.", "szept.", "okt.",
                "nov.", "dec.",
            ],
            Self::El => [
                "Ιαν", "Φεβ", "Μαρ", "Απρ", "Μαΐ", "Ιουν", "Ιουλ", "Αυγ", "Σεπ", "Οκτ", "Νοε",
                "Δεκ",
            ],
            Self::Uk => [
                "січ.",
                "лют.",
                "бер.",
                "квіт.",
                "трав.",
                "черв.",
                "лип.",
                "серп.",
                "вер.",
                "жовт.",
                "лист.",
                "груд.",
            ],
            Self::He => [
                "ינו׳", "פבר׳", "מרץ", "אפר׳", "מאי", "יוני", "יולי", "אוג׳", "ספט׳", "אוק׳",
                "נוב׳", "דצמ׳",
            ],
        };
        names[month as usize - 1]
    }
    pub fn clock(self, now: OffsetDateTime, hour24: bool, seconds: bool) -> String {
        let base = self.clock_base(now, hour24);
        if !seconds {
            return base;
        }
        let tail = format!(":{:02}", now.second());
        match base.find(' ') {
            // Turkish puts the period before the time.
            Some(space) if self != Self::Tr => {
                format!("{}{tail}{}", &base[..space], &base[space..])
            }
            _ => format!("{base}{tail}"),
        }
    }
    fn clock_base(self, now: OffsetDateTime, hour24: bool) -> String {
        if hour24 {
            return if matches!(self, Self::En | Self::Tr) {
                format!("{:02}:{:02}", now.hour(), now.minute())
            } else {
                format!("{}:{:02}", now.hour(), now.minute())
            };
        }
        let hour = match now.hour() % 12 {
            0 => 12,
            value => value,
        };
        if self == Self::Tr {
            let period = if now.hour() >= 12 { "ÖS" } else { "ÖÖ" };
            format!("{period} {hour}:{:02}", now.minute())
        } else {
            let period = match (self, now.hour() >= 12) {
                (Self::Ca, false) => "a. m.",
                (Self::Ca, true) => "p. m.",
                (Self::Hu, false) => "de.",
                (Self::Hu, true) => "du.",
                (Self::El, false) => "π.μ.",
                (Self::El, true) => "μ.μ.",
                (Self::Bg, false) => "пр.об.",
                (Self::Bg, true) => "сл.об.",
                (Self::Uk, false) => "дп",
                (Self::Uk, true) => "пп",
                (Self::He, false) => "לפנה״צ",
                (Self::He, true) => "אחה״צ",
                (_, false) => "AM",
                (_, true) => "PM",
            };
            format!("{hour}:{:02} {period}", now.minute())
        }
    }
}
pub fn deserialize_language<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Language, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    // Only string preferences are language codes; tolerate old or malformed values.
    Ok(match value {
        serde_json::Value::String(_) => Language::deserialize(value).unwrap_or_default(),
        _ => Language::default(),
    })
}

#[cfg(test)]
mod tests {

    use super::*;

    /// Labels of the minimal Home. Other languages show them in English.
    const ENGLISH_ONLY: [&str; 14] = [
        "secondsShort",
        "minutesShort",
        "favoriteSize",
        "rowSize",
        "quietAfter",
        "dimAfter",
        "dimLevel",
        "sizeSmall",
        "sizeMedium",
        "sizeLarge",
        "addRow",
        "removeRow",
        "rowAdded",
        "rowRemoved",
    ];

    #[test]
    fn every_message_has_all_languages_and_no_empty_values() {
        for (key, entry) in messages() {
            for language in Language::ALL {
                if ENGLISH_ONLY.contains(&key.as_str()) && language != Language::En {
                    continue;
                }
                assert!(
                    !entry
                        .get(language.code())
                        .unwrap_or_else(|| panic!("Missing {key} / {}", language.code()))
                        .is_empty()
                );
            }
        }
    }
    #[test]
    fn every_translation_preserves_the_english_message_placeholders() {
        fn placeholders(message: &str) -> std::collections::BTreeSet<&str> {
            message
                .split('{')
                .skip(1)
                .map(|part| {
                    part.split_once('}')
                        .expect("Unclosed message placeholder")
                        .0
                })
                .collect()
        }

        for (key, entry) in messages() {
            let expected = placeholders(&entry["en"]);
            for language in Language::ALL {
                if ENGLISH_ONLY.contains(&key.as_str()) && language != Language::En {
                    continue;
                }
                assert_eq!(
                    placeholders(&entry[language.code()]),
                    expected,
                    "Mismatched placeholders in {key} / {}",
                    language.code()
                );
            }
        }
    }

    #[test]
    fn short_dates_handle_weekends_and_month_boundaries() {
        let first = OffsetDateTime::parse(
            "2026-08-01T12:00:00Z",
            &time::format_description::well_known::Rfc3339,
        )
        .unwrap();
        assert_eq!(Language::Fr.short_date(first), "sam. 1er août");
        assert_eq!(Language::He.short_date(first), "שבת, 1 באוג׳");
        assert_eq!(Language::Bg.short_date(first), "сб, 1.08");
        let sunday = first + time::Duration::DAY;
        assert_eq!(Language::Vi.short_date(sunday), "CN, 2 thg 8");
        assert_eq!(Language::Ru.short_date(sunday), "вс, 2 авг.");
        assert_eq!(Language::Uk.short_date(sunday), "нд, 2 серп.");
    }

    #[test]
    fn portuguese_dates_include_accented_names_and_handle_leap_days() {
        for (date, expected) in [
            ("2024-02-29T00:05:00-03:00", "QUINTA-FEIRA, 29 DE FEVEREIRO"),
            ("2026-03-03T12:00:00-03:00", "TERÇA-FEIRA, 3 DE MARÇO"),
            ("2026-10-24T20:41:00-03:00", "SÁBADO, 24 DE OUTUBRO"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Pt.date(now).to_uppercase(), expected);
        }
    }
    #[test]
    fn french_dates_use_the_ordinal_first_day_and_accented_months() {
        for (date, expected) in [
            ("2026-08-01T09:00:00+02:00", "SAMEDI 1ER AOÛT"),
            ("2026-02-14T12:00:00+01:00", "SAMEDI 14 FÉVRIER"),
            ("2026-12-25T20:41:00+01:00", "VENDREDI 25 DÉCEMBRE"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Fr.date(now).to_uppercase(), expected);
        }
    }

    #[test]
    fn vietnamese_dates_cover_leap_days_and_weekend_names() {
        for (date, expected) in [
            ("2024-02-29T00:05:00+07:00", "THỨ NĂM, 29 THÁNG 2"),
            ("2026-10-24T12:00:00+07:00", "THỨ BẢY, 24 THÁNG 10"),
            ("2026-11-01T20:41:00+07:00", "CHỦ NHẬT, 1 THÁNG 11"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Vi.date(now).to_uppercase(), expected);
        }
    }

    #[test]
    fn dutch_dates_cover_leap_days_and_month_boundaries() {
        for (date, expected) in [
            ("2024-02-29T00:05:00+01:00", "DONDERDAG 29 FEBRUARI"),
            ("2026-05-01T12:00:00+02:00", "VRIJDAG 1 MEI"),
            ("2026-12-27T20:41:00+01:00", "ZONDAG 27 DECEMBER"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Nl.date(now).to_uppercase(), expected);
        }
    }

    #[test]
    fn czech_dates_use_genitive_months_and_accented_names() {
        for (date, expected) in [
            ("2024-02-29T00:05:00+01:00", "ČTVRTEK 29. ÚNORA"),
            ("2026-05-01T12:00:00+02:00", "PÁTEK 1. KVĚTNA"),
            ("2026-09-29T09:00:00+02:00", "ÚTERÝ 29. ZÁŘÍ"),
            ("2026-12-27T20:41:00+01:00", "NEDĚLE 27. PROSINCE"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Cs.date(now), expected);
        }
    }

    #[test]
    fn catalan_dates_and_clock_use_local_conventions() {
        for (date, expected) in [
            ("2026-03-03T09:05:04+01:00", "DIMARTS, 3 DE MARÇ"),
            ("2026-04-01T09:05:04+02:00", "DIMECRES, 1 D’ABRIL"),
            ("2026-08-01T09:05:04+02:00", "DISSABTE, 1 D’AGOST"),
            ("2026-10-21T20:41:00+02:00", "DIMECRES, 21 D’OCTUBRE"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Ca.date(now), expected);
        }
        let now = OffsetDateTime::parse(
            "2026-10-21T20:41:00+02:00",
            &time::format_description::well_known::Rfc3339,
        )
        .unwrap();
        assert_eq!(Language::Ca.clock(now, true, false), "20:41");
        assert_eq!(Language::Ca.clock(now, false, true), "8:41:00 p. m.");
    }

    #[test]
    fn greek_dates_use_genitive_months_and_local_abbreviations() {
        for (day, long, short) in [
            ("2026-01-21", "ΤΕΤΑΡΤΗ 21 ΙΑΝΟΥΑΡΙΟΥ", "Τετ 21 Ιαν"),
            ("2024-02-29", "ΠΕΜΠΤΗ 29 ΦΕΒΡΟΥΑΡΙΟΥ", "Πέμ 29 Φεβ"),
            ("2026-03-21", "ΣΑΒΒΑΤΟ 21 ΜΑΡΤΙΟΥ", "Σάβ 21 Μαρ"),
            ("2026-04-21", "ΤΡΙΤΗ 21 ΑΠΡΙΛΙΟΥ", "Τρί 21 Απρ"),
            ("2026-05-21", "ΠΕΜΠΤΗ 21 ΜΑΪΟΥ", "Πέμ 21 Μαΐ"),
            ("2026-06-21", "ΚΥΡΙΑΚΗ 21 ΙΟΥΝΙΟΥ", "Κυρ 21 Ιουν"),
            ("2026-07-21", "ΤΡΙΤΗ 21 ΙΟΥΛΙΟΥ", "Τρί 21 Ιουλ"),
            ("2026-08-21", "ΠΑΡΑΣΚΕΥΗ 21 ΑΥΓΟΥΣΤΟΥ", "Παρ 21 Αυγ"),
            ("2026-09-21", "ΔΕΥΤΕΡΑ 21 ΣΕΠΤΕΜΒΡΙΟΥ", "Δευ 21 Σεπ"),
            ("2026-10-21", "ΤΕΤΑΡΤΗ 21 ΟΚΤΩΒΡΙΟΥ", "Τετ 21 Οκτ"),
            ("2026-11-21", "ΣΑΒΒΑΤΟ 21 ΝΟΕΜΒΡΙΟΥ", "Σάβ 21 Νοε"),
            ("2026-12-21", "ΔΕΥΤΕΡΑ 21 ΔΕΚΕΜΒΡΙΟΥ", "Δευ 21 Δεκ"),
        ] {
            let now = OffsetDateTime::parse(
                &format!("{day}T08:05:04+02:00"),
                &time::format_description::well_known::Rfc3339,
            )
            .unwrap();
            assert_eq!(Language::El.date(now), long);
            assert_eq!(Language::El.short_date(now), short);
        }
    }

    #[test]
    fn greek_capitals_keep_dialytika_without_tonos() {
        let el = Language::El;
        assert_eq!(el.uppercase("Τετάρτη Μαΐου"), "ΤΕΤΑΡΤΗ ΜΑΪΟΥ");
        assert_eq!(el.uppercase("άέήίόύώ ΆΈΉΊΌΎΏ"), "ΑΕΗΙΟΥΩ ΑΕΗΙΟΥΩ");
        assert_eq!(el.uppercase("ϊϋΐΰ ςσ"), "ΪΫΪΫ ΣΣ");
        assert_eq!(el.uppercase("ε\u{301} ι\u{308}\u{301}"), "Ε Ι\u{308}");
    }

    #[test]
    fn greek_clock_and_saved_language_use_the_greek_locale() {
        let preferences: crate::model::Preferences =
            serde_json::from_value(serde_json::json!({"language": "el"})).unwrap();
        let el = preferences.language;
        assert_eq!(el, Language::El);
        assert_eq!(el.name(), "Ελληνικά");
        assert_eq!(el.geocoding_code(), "el");
        assert_eq!(
            serde_json::to_value(&preferences).unwrap()["language"],
            "el"
        );
        let midnight = OffsetDateTime::UNIX_EPOCH
            .replace_minute(5)
            .unwrap()
            .replace_second(4)
            .unwrap();
        assert_eq!(el.clock(midnight, false, false), "12:05 π.μ.");
        assert_eq!(el.clock(midnight, false, true), "12:05:04 π.μ.");
        assert_eq!(
            el.clock(midnight.replace_hour(12).unwrap(), false, true),
            "12:05:04 μ.μ."
        );
        let evening = midnight.replace_hour(20).unwrap();
        assert_eq!(el.clock(evening, false, false), "8:05 μ.μ.");
        assert_eq!(el.clock(evening, true, true), "20:05:04");
        assert_eq!(el.clock(evening, true, false), "20:05");
    }

    /// Every character the interface can draw exists in a bundled font.
    #[test]
    fn the_bundled_fonts_cover_every_language() {
        let dir = std::env::temp_dir().join(format!("luma-inter-coverage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("inter.woff2");
        let fonts = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/");
        std::fs::copy(format!("{fonts}inter-latin.woff2"), &source).unwrap();
        let status = std::process::Command::new("woff2_decompress")
            .arg(source)
            .status();
        let decoded = std::fs::read(dir.join("inter.ttf"));
        std::fs::remove_dir_all(dir).unwrap();
        assert!(status.expect("woff2_decompress is required").success());
        let inter = crate::font::Font::from_bytes(decoded.unwrap()).unwrap();
        let hebrew = crate::font::Font::from_bytes(
            std::fs::read(format!("{fonts}noto-sans-hebrew.ttf")).unwrap(),
        )
        .unwrap();
        let start = OffsetDateTime::parse(
            "2024-01-01T00:05:04+02:00",
            &time::format_description::well_known::Rfc3339,
        )
        .unwrap();
        let mut missing = std::collections::BTreeSet::new();
        for language in Language::ALL {
            let mut text = language.name().to_string();
            for day in 0..366 {
                let now = start + time::Duration::days(day);
                text.push_str(&language.date(now));
                text.push_str(&language.short_date(now));
            }
            for hour in 0..24 {
                for hour24 in [false, true] {
                    text.push_str(&language.clock(start.replace_hour(hour).unwrap(), hour24, true));
                }
            }
            for key in messages().keys() {
                text.push_str(language.t(key));
                text.push_str(&language.uppercase(language.t(key)));
            }
            for c in text.chars().filter(|c| !c.is_control()) {
                // Marks that only steer the text direction are never drawn.
                if matches!(c, '\u{200e}' | '\u{200f}' | '\u{2066}'..='\u{2069}') {
                    continue;
                }
                if inter.lookup_glyph_index(c) == 0 && hebrew.lookup_glyph_index(c) == 0 {
                    missing.insert((language.code(), c));
                }
            }
        }
        assert!(missing.is_empty(), "Missing glyphs: {missing:?}");
    }

    #[test]
    fn bulgarian_dates_and_clock_use_local_conventions() {
        for (date, expected) in [
            ("2024-02-29T00:05:00+02:00", "ЧЕТВЪРТЪК, 29 ФЕВРУАРИ"),
            ("2026-03-03T09:05:04+02:00", "ВТОРНИК, 3 МАРТ"),
            ("2026-05-24T12:00:00+03:00", "НЕДЕЛЯ, 24 МАЙ"),
            ("2026-09-26T20:41:00+03:00", "СЪБОТА, 26 СЕПТЕМВРИ"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::Bg.date(now), expected);
        }
        let morning = OffsetDateTime::parse(
            "2026-03-03T09:05:04+02:00",
            &time::format_description::well_known::Rfc3339,
        )
        .unwrap();
        assert_eq!(Language::Bg.clock(morning, true, true), "9:05:04");
        assert_eq!(Language::Bg.clock(morning, false, false), "9:05 пр.об.");
        assert_eq!(Language::Bg.clock(morning, false, true), "9:05:04 пр.об.");
        let preferences: crate::model::Preferences =
            serde_json::from_value(serde_json::json!({"language": "bg"})).unwrap();
        assert_eq!(preferences.language, Language::Bg);
        assert_eq!(
            serde_json::to_value(&preferences).unwrap()["language"],
            "bg"
        );
    }

    #[test]
    fn hebrew_dates_cover_leap_days_and_the_week_starting_sunday() {
        for (date, expected) in [
            ("2024-02-29T00:05:00+02:00", "יום חמישי, 29 בפברואר"),
            ("2026-05-01T12:00:00+03:00", "יום שישי, 1 במאי"),
            ("2026-09-19T09:00:00+03:00", "יום שבת, 19 בספטמבר"),
            ("2026-12-27T20:41:00+02:00", "יום ראשון, 27 בדצמבר"),
        ] {
            let now = OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                .unwrap();
            assert_eq!(Language::He.date(now), expected);
        }
        assert_eq!(Language::He.code(), "he");
        assert_eq!(Language::He.name(), "עברית");
        let preferences: crate::model::Preferences =
            serde_json::from_value(serde_json::json!({"language": "he"})).unwrap();
        assert_eq!(preferences.language, Language::He);
        assert_eq!(
            serde_json::to_value(&preferences).unwrap()["language"],
            "he"
        );
    }
}
