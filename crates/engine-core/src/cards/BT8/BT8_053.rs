//! BT8-053 Lighdramon（ライドラモン） — Green/Blue Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Beast], Free.
//! Digivolve: Green Lv.3: Cost 3 / [Digivolve] 2 from [Veemon].
//! Effect: [Special Digivolution Condition] [Digivolve] 2 from [Veemon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Digivolving] Suspend 1 of your opponent's level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: BOTH the printed generic line `Green Lv.3: Cost 3` (authoritative
//!   `digivolve_requirements`) AND the special name-line `[Digivolve] 2 from [Veemon]` (name_exact
//!   "ブイモン", colour-agnostic, cost 2). Same dual-line shape as ST17-06 Rapidmon.
//! - properties: ＜Armor Purge＞ (§16-19, A2 — would-be-deleted, trash the top card to survive).
//! - effect `[When Digivolving]`: pick 1 opponent Digimon of level 4 or lower
//!   (`Filter::opponent_digimon().max_level(4)`) → suspend it (`Op::Suspend`). Mandatory single pick;
//!   no ≤Lv.4 opponent ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_053::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(4),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no ≤Lv.4 opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-053",
    name: "ライドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Suspend 1 of your opponent's level 4 or lower Digimon.",
            "【進化時】Lv.4以下の相手のデジモン1体をレストさせる。",
            "【進化時】使對方1隻Lv.4以下的數碼寶貝休息。",
            "【进化时】将对方1只等级不高于Lv.4的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4_FOE: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4foe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5_FOE: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5foe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Special Digivolution Condition]: digivolves from a [Veemon] for 2 (name-line). Then suspends a
    // ≤Lv.4 opponent; the Lv.5 opponent is out of range.
    #[test]
    fn armor_digivolves_from_veemon_and_suspends_le_lv4() {
        let reg = Registry::new(vec![&CARD, &VEEMON, &LV4_FOE, &LV5_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-VEE"]));
        g.players[0].hand = vec!["BT8-053".into()];
        g.players[0].deck = vec!["T-VEE".into()];
        g.players[1].battle.push(inst(10, &["T-L4"])); // Lv.4 → candidate
        g.players[1].battle.push(inst(11, &["T-L5"])); // Lv.5 → out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "Lv.4 opponent is a candidate");
                    assert!(
                        !options.contains(&11),
                        "Lv.5 opponent is out of the ≤Lv.4 scope"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT8-053")
        );
        assert_eq!(c.memory, 3, "[Digivolve] 2 from [Veemon] (5 − 2)");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "Lv.4 foe suspended"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended,
            "Lv.5 foe untouched"
        );
    }
}
