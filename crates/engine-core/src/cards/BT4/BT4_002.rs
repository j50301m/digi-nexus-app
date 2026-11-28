//! BT4-002 Bukamon（プカモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: [When Attacking] Trash the bottom digivolution card of 1 of your opponent's
//!         level 4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! A Digi-Egg is always a digivolution card under the attacker, so its printed
//! `[When Attacking]` is an inherited effect (`ActiveAt::Inherited`): live while Bukamon sits
//! under the attacking Digimon. Mandatory single-target pick of an opponent Lv.≤4 Digimon →
//! `Op::TrashBottomDigivolution { count: Declared::Fixed(1) }` (the oldest under-card). A target with no
//! digivolution card still resolves (the op trashes up to 1, no-op if none). No candidate ⇒ no
//! prompt (`Outcome::Nothing`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_002::TRASH_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-002",
    name: "プカモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's level 4 or lower Digimon.",
            "【アタック時】Lv.4以下の相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻LV4以下數碼寶貝的進化元卡1張。",
            "【攻击时】丢弃对方1只等级不高于Lv.4的数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().max_level(4),
                        false,
                        &TRASH_PICK,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![Op::TrashBottomDigivolution {
                            iid,
                            count: Declared::Fixed(1),
                        }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trashes_bottom_digivolution_of_low_level_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP, &BASE, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-002", "T-TOP"]));
        // A Lv.4 opponent with one under-card (BASE) — eligible.
        g.players[1].battle.push(inst(10, &["T-BASE", "T-LV4"]));
        // A Lv.5 opponent — NOT eligible (level > 4).
        g.players[1].battle.push(inst(11, &["T-BASE", "T-LV5"]));
        g.players[1].security = vec!["T-BASE".into(), "T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                    assert!(options.contains(&10), "the Lv.4 target is eligible");
                    assert!(!options.contains(&11), "the Lv.5 target is out of range");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tgt = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            tgt.stack(),
            vec!["T-LV4".to_string()],
            "bottom under-card trashed"
        );
    }
}
