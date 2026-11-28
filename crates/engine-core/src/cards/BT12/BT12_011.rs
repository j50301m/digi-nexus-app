//! BT12-011 Shoutmon (King Version)（シャウトモン キングVer.） — digimon / red / Lv.4 / DP 4000 / play 5 / Champion / Data / [Mini Dragon]·[Xros Heart].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: [特殊進化] 〔進化〕≪セーブ≫の記述があるLv.3から2
//! 【登場時】【進化時】自分の手札から、「工藤タイキ」か「天野ユウ」か「明石タギル」1枚をコストを支払わずに登場できる。【消滅時】≪セーブ≫。その後、自分のトラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置く。
//! [特殊登場] デジクロス-2:≪セーブ≫の記述があるデジモンカード1枚
//! Inherited: 【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::card_query::catalog::bt12_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_011::DELETE_PICK;
use crate::decision::prompt::catalog::bt12_011::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt12_011::SAVE_FROM_TRASH_HOST;
use crate::decision::prompt::catalog::bt12_011::SAVE_FROM_TRASH_PICK;

fn taiki_yuu_or_tagiru(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (query::NAME_EXACT_1.matches(&d)
            || query::NAME_EXACT_2.matches(&d)
            || query::NAME_EXACT_3.matches(&d))
}

fn play_one_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], taiki_yuu_or_tagiru, &PLAY_TAMER_GATE)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            place_save_text_under_tamer(
                ctx,
                &SAVE_FROM_TRASH_PICK,
                &SAVE_FROM_TRASH_HOST,
                &crate::card_query::catalog::bt12_011::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &SAVE_FROM_TRASH_PICK,
            &SAVE_FROM_TRASH_HOST,
            &crate::card_query::catalog::bt12_011::SAVE_TEXT,
        ),
    }
}

/// "If this Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print.
fn carrier_prints_save(ctx: &Ctx) -> bool {
    ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_011::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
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
    number: "BT12-011",
    prints_save: true,
    name: "シャウトモン キングVer.",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 2 from Lv.3 w/＜Save＞ in text (§4-23, colour-agnostic).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON, crate::TypeTrait::XROS_HEART],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            prints_save: true,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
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
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞. Then, place 1 Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.",
                "【消滅時】≪セーブ≫。その後、自分のトラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置く。",
                "【消滅時】《儲存》。之後，從我方廢卡區中，將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】《保存》。此后，从我方的废弃区中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may play 1 [Taiki Kudo], [Yuu Amano], or [Tagiru Akashi] from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、「工藤タイキ」か「天野ユウ」か「明石タギル」1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方手牌中，1張「工藤大樹」或「天野悠」或「明石小進」不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张“工藤大器”或“天野悠”或“明石激”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_one_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_one_tamer(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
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

    static TAIKI: CardDef = CardDef {
        number: "T-TAIKI",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SAVE_DIGI: CardDef = CardDef {
        number: "T-SD",
        name: "SaveDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0] [On Play]: play King directly from hand → free-play [Taiki Kudo] from hand.
    #[test]
    fn on_play_plays_named_tamer_free() {
        let reg = Registry::new(vec![&CARD, &TAIKI, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-011".into(), "T-TAIKI".into()];
        g.players[0].deck = vec!["T-S3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAIKI")),
            "[Taiki Kudo] played free from the printed [On Play]"
        );
    }

    // effect[3] inherited [When Attacking]: the carrier prints ＜Save＞ (the buried King itself) →
    // delete 1 opponent Digimon with 4000 DP or less.
    #[test]
    fn inherited_when_attacking_deletes_when_carrier_prints_save() {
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
        static TOPMON: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP4000, &TOPMON, &SAVE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // BT12-011 is BURIED so its inherited box is live; the TOP is what decides whether this
        // Digimon has ＜Save＞ in its text (§4-23-2), so the top is the one printing it.
        g.players[0]
            .battle
            .push(inst(1, &["BT12-011", "T-SAVETOP"]));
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

    // [On Play] via digivolve: free-play [Taiki Kudo] from hand.
    #[test]
    fn when_digivolving_plays_named_tamer_free() {
        let reg = Registry::new(vec![&CARD, &TAIKI, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT12-011".into(), "T-TAIKI".into()];
        g.players[0].deck = vec!["T-S3".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAIKI")),
            "[Taiki Kudo] played free"
        );
    }

    // [On Deletion]: ＜Save＞ (this under a Tamer) + place a Save-text Digimon from trash under a Tamer.
    #[test]
    fn on_deletion_save_and_place_from_trash() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
        let reg = Registry::new(vec![&CARD, &TAMER, &SAVE_DIGI, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-011"])); // King to be deleted (will ＜Save＞)
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer host
        g.players[0].trash = vec!["T-SD".into()]; // a Save-text Digimon already in trash
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the selected Tamer destination");
                    e.answer_choice(Answer::Indices(vec![0, host]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-011"),
            "King saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-SD"),
            "the trash Save-text Digimon was placed under the Tamer too"
        );
    }
    #[test]
    fn save_finishes_before_the_independent_mandatory_trash_step() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL66",
            name: "Deleter",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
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
        for card in [
            &CARD,
            &crate::cards::card_bt12_037::CARD,
            &crate::cards::card_bt12_051::CARD,
            &crate::cards::card_bt12_063::CARD,
            &crate::cards::card_bt12_064::CARD,
            &crate::cards::card_bt12_077::CARD,
        ] {
            for (save, other) in [(true, true), (false, true), (true, false), (false, false)] {
                let reg = Registry::new(vec![card, &TAMER, &SAVE_DIGI, &DELETER]);
                let mut g = Game::new();
                g.turn = 1;
                g.phase = Phase::Main;
                g.turn_count = 3;
                g.next_iid = 30;
                g.players[0].battle = vec![inst(1, &[card.number]), inst(2, &["T-TM"])];
                g.players[0].trash = if other { vec!["T-SD".into()] } else { vec![] };
                g.players[1].battle.push(inst(3, &["T-DEL66"]));
                let mut e = Engine::new(g, &reg);
                assert_eq!(
                    e.act(Action::ActivateMain { iid: 3 }),
                    StepResult::AwaitDecision
                );
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseDigimon { min: 0, max: 1, .. }
                ));
                let result = e.answer_choice(Answer::Iids(if save { vec![2] } else { vec![] }));
                if save && !other {
                    assert_eq!(result, StepResult::Idle);
                    assert!(e.committed().players[0].trash.is_empty());
                    assert_eq!(
                        e.committed().players[0].battle[0].stack(),
                        &[card.number, "T-TM"]
                    );
                    continue;
                }
                assert_eq!(result, StepResult::AwaitDecision);
                let DecisionKind::ChooseGrouped {
                    groups,
                    allow_none,
                    locations,
                    ..
                } = &e.decision().unwrap().kind
                else {
                    panic!(
                        "{} Save={save}: the mandatory tail selects a trash card and its host together",
                        card.number
                    );
                };
                assert!(!allow_none, "the independent tail is mandatory");
                assert_eq!(groups.len(), 2);
                assert!(groups.iter().all(|group| group.min == 1 && group.max == 1));
                let target = locations
                    .iter()
                    .position(|location| {
                        location.as_ref().is_some_and(|location| location.iid == 2)
                    })
                    .expect("the selected Tamer destination");
                let host = e.game().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap();
                assert_eq!(host.stack().iter().any(|id| id == card.number), save);
                assert_eq!(
                    e.game().players[0].trash.iter().any(|id| id == card.number),
                    !save
                );
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![0, target])),
                    StepResult::Idle
                );
                let host = e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap();
                assert_eq!(host.stack().iter().any(|id| id == "T-SD"), other);
                assert_eq!(
                    host.stack().iter().filter(|id| *id == card.number).count(),
                    usize::from(save || !other)
                );
            }
        }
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
                    "BT12-011".to_string(),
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
