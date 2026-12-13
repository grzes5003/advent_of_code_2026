macro_rules! register_days {
    ($($module:ident => $ty:ident),* $(,)?) => {
        $(pub mod $module;)*

        pub static DAYS: &[&dyn crate::core::RunnableDay] = &[
            $(&crate::core::DayAdapter::<$module::$ty>::new()),*
        ];

        /// Returns the static registry of all implemented Advent of Code days.
        pub fn registry() -> crate::core::Registry {
            crate::core::Registry::new(DAYS)
        }
    };
}

register_days! {
    day00 => Day00,
    day01 => Day01,
    day02 => Day02,
    day03 => Day03,
    day04 => Day04,
    day05 => Day05,
    day06 => Day06,
    day07 => Day07,
}
