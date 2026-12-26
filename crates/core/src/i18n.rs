//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
use std::sync::OnceLock;

#[cfg(not(test))]
mod current {
    use super::Lang;
    use std::sync::atomic::{AtomicU8, Ordering};

    static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);

    pub fn set(lang: Lang) {
        LANGUAGE.store(lang as u8, Ordering::Relaxed);
    }
    pub fn is(lang: Lang) -> bool {
        LANGUAGE.load(Ordering::Relaxed) == lang as u8
    }
}

// Unit tests run concurrently. Each test starts in English regardless of its neighbours.
#[cfg(test)]
mod current {
    use super::Lang;
    use std::cell::Cell;

    thread_local! {
        static LANGUAGE: Cell<Lang> = const { Cell::new(Lang::En) };
    }
    pub fn set(lang: Lang) {
        LANGUAGE.set(lang);
    }
    pub fn is(lang: Lang) -> bool {
        LANGUAGE.get() == lang
    }
}

pub use current::set as set_language;

pub fn polish() -> bool {
    current::is(Lang::Pl)
}
pub fn chinese() -> bool {
    current::is(Lang::ZhCn)
}

type Table = HashMap<&'static str, &'static str>;
fn parse(source: &'static str) -> Table {
    source.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn pl() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| parse(include_str!("pl.txt")))
}
fn zh() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| parse(include_str!("zh-cn.txt")))
}

pub fn tr(en: &'static str) -> &'static str {
    let table = if chinese() {
        zh()
    } else if polish() {
        pl()
    } else {
        return en;
    };
    table.get(en).copied().unwrap_or(en)
}
pub fn known(en: &str) -> bool {
    pl().contains_key(en) && zh().contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = if chinese() {
        match one {
            "file" => "个文件",
            "item" => "项",
            "character" => "个字符",
            "day" => "天",
            "window" => "个窗口",
            "agent waits for you" => "个智能体等待回应",
            "agent at work" => "个智能体正在工作",
            "account with limits" => "个有额度信息的账户",
            "reset left to use" => "次重置机会可用",
            _ => many,
        }
    } else if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

pub fn weekday(w: usize) -> &'static str {
    if chinese() {
        ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"][w % 7]
    } else if polish() {
        DAYS_PL[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if chinese() {
        ["周一", "周二", "周三", "周四", "周五", "周六", "周日"][w % 7]
    } else if polish() {
        SHORT_PL[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if chinese() {
        ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"][i]
    } else if polish() {
        MONTHS_PL_NOM[i]
    } else {
        MONTHS[i]
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if chinese() {
        format!("{}{}日 {}", month(d.m), d.d, weekday(d.weekday()))
    } else if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese_catalog() {
        assert_eq!(zh().len(), pl().len());
        for key in pl().keys() {
            let value = zh()[key];
            assert!(!value.trim().is_empty(), "{key}");
            assert_eq!(key.matches("{}").count(), value.matches("{}").count(), "{key}");
        }
    }

    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_language(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_language(Lang::ZhCn);
        assert_eq!(tr("Settings"), "设置");
        assert_eq!(tr("Bluetooth"), "蓝牙");
        assert_eq!(tr("Quiet"), "勿扰模式");
        assert_ne!(tr("Quiet"), tr("Mute"));
        assert_eq!(crate::date::clock(785, false), "下午1:05");
        assert_eq!(crate::date::exact(90), "1分30秒");
        assert_eq!(std::thread::spawn(|| tr("Settings")).join().unwrap(), "Settings");
        assert_eq!(f(3), "3 个文件");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月24日 星期四");
        set_language(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
