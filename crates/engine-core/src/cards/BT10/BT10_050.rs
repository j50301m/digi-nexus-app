//! BT10-050 WezenGammamon（ウェズンガンマモン） — Green Digimon, Lv.4, DP 6000, play cost 5, Champion, [Ceratopsian], Data.
//! (DATA CORRECTION: the `cards.jsonl` dump has `dp:null/level:3/Rookie` — WRONG. The Q&A oracle is
//! authoritative: Green, Lv.4 Champion, DP 6000, cost 5, Data, Ceratopsian.)
//! Digivolve: Green Lv.3: Cost 2.
//! Special Digivolution Condition: [Digivolve] 2 from [Gammamon].
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any
//!           security checks it normally would.)
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: printed Green Lv.3 cost 2 + the special name line [Digivolve] 2 from [Gammamon]
//!   (`name_exact: Some("ガンマモン")`, level 3, cost 2 — bare-bracket exact name).
//! - properties: ＜Piercing＞ (§16-7) printed icon — the only box.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-050",
    name: "ウェズンガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 2 from [Gammamon].
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CERATOPSIAN],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[PassiveEffectRef::Property(0)],
        id: "upper-passive",
        registrations: &[],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any security checks it normally would.)",
            "≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）",
            "《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）",
            "《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，在攻击结束前进行判定）",
        ),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrected_stats_and_special_line() {
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.form.as_trait(), ["成熟期"]);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.colors, &[Color::Green]);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンマモン") && r.cost == 2),
            "[Digivolve] 2 from [Gammamon] line present"
        );
    }
}
