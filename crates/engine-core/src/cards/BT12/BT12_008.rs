//! BT12-008 Shoutmon（シャウトモン） — digimon / red / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Mini Dragon]·[Xros Heart].
//! Digivolve: colors red; cost 0; level 2.
//! Effect: [特殊進化] 〔進化〕≪セーブ≫の記述があるLv.2から0
//! 【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）
//! Inherited: 【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_008::DELETE_PICK;

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_008::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    })
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if !carrier_prints_save(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-008",
    prints_save: true,
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 0 from Lv.2 w/＜Save＞ in text (§4-23, colour-agnostic).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、DP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static EGG_SAVE: CardDef = CardDef {
        number: "T-ES",
        name: "SaveEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        form: Form::InTraining,
        level: CardNumber::new(2),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static EGG_PLAIN: CardDef = CardDef {
        number: "T-EP",
        name: "PlainEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        form: Form::InTraining,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP4000: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Special digivolution: a Lv.2 ＜Save＞-text egg accepts the special "from Lv.2 w/Save" line (cost 0).
    #[test]
    fn special_digivolve_from_save_lv2() {
        let reg = Registry::new(vec![&CARD, &EGG_SAVE, &EGG_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ES"])); // a Lv.2 ＜Save＞-text source
        g.players[0].hand = vec!["BT12-008".into()];
        g.players[0].deck = vec!["T-EP".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let stacked = e.committed().players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            stacked.and_then(|i| i.stack_top()).map(String::as_str),
            Some("BT12-008"),
            "digivolved via the from-Save line"
        );
    }

    // A plain (non-Save) Digimon top to carry the BURIED Shoutmon — its attack drives the
    // inherited box, and §4-23-2: with this top, the Digimon does NOT have ＜Save＞ in its text.
    static TOPMON: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[0] [On Deletion] ＜Save＞: a deleted Shoutmon may be placed under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static TAMER: CardDef = CardDef {
            number: "T-TAM",
            name: "Tammon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-008"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ), // accept ＜Save＞
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-008"),
            "Shoutmon Saved under the Tamer"
        );
    }

    // inherited [When Attacking]: the TOP prints ＜Save＞, so this Digimon has it in its text
    // (§4-23-2) → delete 1 opp ≤4000.
    #[test]
    fn inherited_when_attacking_deletes_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &OPP4000, &TOPMON, &SAVE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // BT12-008 is BURIED so its inherited box is live; the TOP is what decides whether this
        // Digimon has ＜Save＞ in its text (§4-23-2), so the top is the one printing it.
        g.players[0]
            .battle
            .push(inst(1, &["BT12-008", "T-SAVETOP"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].battle.len(),
            0,
            "deleted the 4000-DP opponent"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-008".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            c.players[1].battle.is_empty()
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
