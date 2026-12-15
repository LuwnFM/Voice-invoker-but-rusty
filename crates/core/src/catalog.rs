//! Exact built-in Invoker data from Voice Invoker 1.1.2a.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spell {
    pub id: &'static str,
    pub name: &'static str,
    pub combo: &'static str,
    pub target: bool,
    pub legacy: &'static [&'static str],
    pub ready: &'static [&'static str],
    pub expanded: &'static [&'static str],
}

pub const SPELLS: &[Spell] = &[
    Spell {
        id: "invoker_cold_snap",
        name: "Cold Snap",
        combo: "QQQ",
        target: true,
        legacy: &[
            "колд с нэп",
            "колд",
            "холод",
            "заморозка",
            "длительная дрожь сад рона",
            "длительная дрожь",
            "обрати хрупкость льда",
            "хрупкость льда",
        ],
        ready: &["дрожь"],
        expanded: &[
            "колд снэп",
            "длительная дрожь садрона",
            "обрети хрупкость льда",
            "колдснеп",
            "колдснап",
        ],
    },
    Spell {
        id: "invoker_ghost_walk",
        name: "Ghost Walk",
        combo: "QQW",
        target: false,
        legacy: &[
            "гост волк",
            "походка призрака",
            "я ускользая из вида",
            "я ускользает из вида",
            "дух летаргии",
            "призрак мира",
            "призрак мирона",
        ],
        ready: &["невидимость"],
        expanded: &[
            "я ускользаю из вида",
            "призрак мирота",
            "инвиз",
            "гостволк",
        ],
    },
    Spell {
        id: "invoker_ice_wall",
        name: "Ice Wall",
        combo: "QQE",
        target: false,
        legacy: &[
            "айс вол",
            "бастион горести",
            "стенка",
            "ледяная стена",
            "гибельной стена кори икса",
            "гибельной стена",
            "белая пустошь зовёт",
            "белая пустошь",
        ],
        ready: &["ледяная стенка"],
        expanded: &[
            "гибельная стена корикса",
            "айсвол",
            "айсволл",
        ],
    },
    Spell {
        id: "invoker_emp",
        name: "EMP",
        combo: "WWW",
        target: true,
        legacy: &[
            "эмп",
            "и эм пи",
            "импульс",
            "экстра мана пульс",
            "мана пульс",
            "пульс шима ре",
            "недоброе коло вращение эндо леона",
            "недоброе коло вращение",
        ],
        ready: &["выжигание маны"],
        expanded: &[
            "экстрагирующий мана пульс",
            "пульс шимарэ",
            "недоброе коловращение эндолеона",
            "емп",
            "емипи",
            "манабёрн",
        ],
    },
    Spell {
        id: "invoker_tornado",
        name: "Tornado",
        combo: "WWQ",
        target: true,
        legacy: &[
            "мои враги парят",
            "ветра",
            "торнадо",
            "когти торна руса",
            "когти торнадо",
        ],
        ready: &["вихрь", "смерч"],
        expanded: &[
            "когти торнаруса",
            "торнадка",
        ],
    },
    Spell {
        id: "invoker_alacrity",
        name: "Alacrity",
        combo: "WWE",
        target: true,
        legacy: &[
            "ала кри ти",
            "рвение экспорта",
            "ускорение",
            "узри истинную скорость",
            "истинную скорость",
            "заклятие стремительности гас тера",
            "заклятие стремительности",
        ],
        ready: &[],
        expanded: &[
            "алакрити",
            "рвение эксорта",
            "заклятие стремительности гастера",
            "алакритос",
        ],
    },
    Spell {
        id: "invoker_sun_strike",
        name: "Sun Strike",
        combo: "EEE",
        target: true,
        legacy: &[
            "сан страйк",
            "солнечный удар",
            "заклятье испепелить хар лека",
            "заклятье испепеляющий",
            "экспорт трио нис",
            "экспорт три солар",
        ],
        ready: &["сан саныч"],
        expanded: &[
            "заклятье испепеления харлека",
            "эксорт трионис",
            "санстрайк",
            "санстрайкер",
        ],
    },
    Spell {
        id: "invoker_forge_spirit",
        name: "Forge Spirit",
        combo: "EEQ",
        target: false,
        legacy: &[
            "морж спирит",
            "форс спирит",
            "моржи",
            "духи",
            "элементы горя",
            "элемент али горя",
            "хитроумные конструкции кальвина",
            "хитроумные конструкции",
            "разрушители из воли и брони",
            "союзник из ниоткуда",
        ],
        ready: &[],
        expanded: &[
            "форж спирит",
            "форжи",
            "элементали горя",
            "форджи",
            "фордж",
            "форжик",
            "форжики",
        ],
    },
    Spell {
        id: "invoker_chaos_meteor",
        name: "Chaos Meteor",
        combo: "EEW",
        target: true,
        legacy: &[
            "котлета",
            "метеор",
            "хаос метеор",
            "узрите теплеть",
            "узрите тефлон",
            "пиро класс бездны",
            "огонь небес тара ка",
            "огонь небес",
            "небесное инферно",
            "карно сфера бездны галла рона",
            "карно сфера бездны",
        ],
        ready: &["пельмень", "мясной шар"],
        expanded: &[
            "узрите тефтель",
            "пироклазм бездны",
            "огонь небес тарака",
            "карносфера бездны галларона",
            "тефтелька",
            "фрикаделька",
        ],
    },
    Spell {
        id: "invoker_deafening_blast",
        name: "Deafening Blast",
        combo: "QWE",
        target: true,
        legacy: &[
            "де фен инг бласт",
            "бласт",
            "звуковой бум",
            "три сферический взрыв",
            "оглушающий трио",
            "звуковой обездвижить булл фонтан",
            "звуковой обездвижить",
        ],
        ready: &[],
        expanded: &[
            "дефенинг бласт",
            "трисферический взрыв",
            "оглушающее трио",
            "звуковой обездвиживатель булуфонта",
            "бластик",
            "дизарм",
        ],
    },
    Spell {
        id: "invoker_cataclysm",
        name: "Cataclysm",
        combo: "EEE",
        target: false,
        legacy: &[
            "катаклизма",
            "катаклизмы",
            "катаклизмов",
            "ката клизм",
        ],
        ready: &["катаклизм", "взрыв жопы", "взрыв жопа", "взорви жопу", "жопа взорвалась", "взрывай жопу"],
        expanded: &[

        ],
    },
];

impl Spell {
    pub fn phrases(&self, expanded: bool) -> impl Iterator<Item = &'static str> + '_ {
        self.legacy.iter().copied().chain(self.ready.iter().copied()).chain(
            self.expanded.iter().copied().filter(move |_| expanded),
        )
    }

    /// Runtime extensions are separate from the immutable 143-phrase audit corpus.
    pub fn intent_phrases(&self, expanded: bool) -> impl Iterator<Item = &'static str> + '_ {
        let extra: &[&str] = if expanded && self.id == "invoker_ice_wall" { &["айс волл"] } else { &[] };
        self.phrases(expanded).chain(extra.iter().copied())
    }

    pub fn prepared_id(&self) -> &'static str {
        if self.id == "invoker_cataclysm" {
            "invoker_sun_strike"
        } else {
            self.id
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn exact_catalog_counts_and_unique_phrases() {
        assert_eq!(SPELLS.len(), 11);
        assert_eq!(SPELLS.iter().map(|s| s.legacy.len()).sum::<usize>(), 81);
        assert_eq!(SPELLS.iter().map(|s| s.ready.len()).sum::<usize>(), 15);
        assert_eq!(SPELLS.iter().map(|s| s.expanded.len()).sum::<usize>(), 47);
        let phrases: Vec<_> = SPELLS.iter().flat_map(|s| s.phrases(true)).collect();
        assert_eq!(phrases.len(), 143);
        assert_eq!(phrases.iter().collect::<HashSet<_>>().len(), 143);
    }
}
