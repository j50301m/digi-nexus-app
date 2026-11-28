//! BT3-025 ExVeemon（エクスブイモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, Champion, [Mythical Dragon], Free.
//! Digivolve: Lv.3 Blue: Cost 2.
//! Effect: [When Digivolving] Unsuspend 1 of your level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Digivolving]`: a mandatory labeled pick of 1 of your Lv.4-or-lower Digimon to
//! `Op::Unsuspend` (skip if none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_025::UNSUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let target =
        ctx.pick_digimon_prompt(Filter::your_digimon().max_level(4), false, &UNSUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::Unsuspend { iid })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-025",
    name: "エクスブイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Unsuspend 1 of your level 4 or lower Digimon.",
            "【進化時】Lv.4以下の自分のデジモン1体をアクティブにする。",
            "【進化時】將我方1隻Lv.4以下的數碼寶貝置為活動狀態。",
            "【进化时】将我方1只等级不高于Lv.4的数码宝贝转换为活跃状态",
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

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Digivolve into ExVeemon → unsuspend a chosen Lv.4-or-lower Digimon (the suspended Lv.4).
    #[test]
    fn when_digivolving_unsuspends_low_level() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // digivolve source
        g.players[0].battle.push(inst(2, &["T-LV4"], true)); // suspended Lv.4 — eligible
        g.players[0].battle.push(inst(3, &["T-LV5"], true)); // Lv.5 — NOT eligible
        g.players[0].hand = vec!["BT3-025".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!options.contains(&3), "Lv.5 is out of scope");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
    }
}
