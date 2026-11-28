//! EX10-067 Ryoma Mogami.
//! tamer; purple; play cost 4; level none; DP none.
//! Traits: Hunter.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 or less memory, set it to 3.[Your Turn] When any of your Digimon digivolve into a Digimon with ＜Save＞ in its text, by suspending this Tamer and placing 1 Digimon card with ＜Save＞ in its text from under your Tamers as that Digimon's bottom digivolution card, that Digimon gains ＜Alliance＞ for the turn.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_067::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_067::PLACE_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// A ＜Save＞-text Digimon card (the under-Tamer placement candidate; `prints_save` models §4-23).
fn save_text_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_067::SAVE_TEXT.matches(&d)
}

/// effect[1] `[Your Turn]`: when your Digimon digivolve into a ＜Save＞-text Digimon, suspend this Tamer
/// and place a ＜Save＞-text card from under your Tamers under that Digimon; it gains ＜Alliance＞.
static DIGIVOLVE_SAVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::PlaceUnderTamerCard {
            destination: CostPlacementHost::Field {
                candidates: |ctx| {
                    if ctx.game.turn() != ctx.controller {
                        return vec![];
                    }
                    let Event::Digivolved { iid, .. } = &ctx.event else {
                        return vec![];
                    };
                    ctx.game
                        .battle(ctx.controller)
                        .find(|inst| inst.iid() == *iid)
                        .filter(|_| {
                            ctx.game.live_top(ctx.registry, iid).is_some_and(|d| {
                                d.is_digimon_card()
                                    && crate::card_query::catalog::ex10_067::SAVE_TEXT.matches(&d)
                            })
                        })
                        .map(|_| iid.clone())
                        .into_iter()
                        .collect()
                },
                prompt: &PLACE_PICK,
                auto_single: true,
            },
            accept: Some(save_text_digimon),
            auto_single: false,
            prompt: &PLACE_PICK,
            bottom: true,
        }),
    )),
    benefit: &EffectStage::Process(|_ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(1)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![host],
            keyword: Kw::Alliance,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-067",
    name: "最上リョウマ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUNTER],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon with ＜Save＞ in its text, by suspending this Tamer and placing 1 Digimon card with ＜Save＞ in its text from under your Tamers as that Digimon's bottom digivolution card, that Digimon gains ＜Alliance＞ for the turn.",
                "【自分のターン】自分のデジモンが≪セーブ≫の記述があるデジモンに進化したとき、このテイマーをレストさせ、自分のテイマーの下から、≪セーブ≫の記述があるデジモンカード1枚をそのデジモンの進化元の下に置くことで、ターン終了まで、そのデジモンは≪連携≫を得る。",
                "【我方回合】我方數碼寶貝進化成有記載《儲存》的數碼寶貝時，使此馴獸師休息，從我方馴獸師下面，將1張有記載《儲存》的數碼寶貝卡放置在該數碼寶貝的進化元下面，在回合結束前，該數碼寶貝獲得《聯手》。",
                "【我方的回合】当我方数码宝贝进化成记述有《保存》的数码宝贝时，可将此驯兽师转换为休息状态，然后从我方驯兽师的下方，将1张记述有《保存》的数码宝贝卡牌置于该数码宝贝的进化源最下方，直到回合结束为止，该数码宝贝获得《联协》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DIGIVOLVE_SAVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Save＞-text Lv.4 Digimon (the digivolved-into top that arms the trigger AND the under-Tamer card).
    static SAVE4: CardDef = CardDef {
        number: "T-SAV4",
        name: "Save4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A ＜Save＞-text Digimon card meant to sit under a Tamer (the placed material).
    static SAVE_MAT: CardDef = CardDef {
        number: "T-SAVM",
        name: "Savematmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    // A non-＜Save＞ Lv.4 top (same line) — the ＜Save＞-text gate must reject it.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 4);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["ハンター"]
        );
        assert_eq!(CARD.effects.len(), 3);
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::WhenYouDigivolve))
        );
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["EX10-067"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // box #1 [Your Turn] (real drive): a REAL digivolve into a ＜Save＞-text card makes this Tamer
    // suspend, move the ＜Save＞ card out from under itself onto the digivolved host, and grant
    // ＜Alliance＞ for the turn.
    #[test]
    fn digivolve_into_save_real_suspends_places_and_grants_alliance() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &SAVE_MAT, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        // The Tamer (iid 1) with a ＜Save＞-text material stored UNDER it (stack idx 0, below the top).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-SAVM", "EX10-067"]));
        g.players[0].battle.push(stack_of(2, &["T-B3"])); // the Lv.3 digivolve source
        g.players[0].hand = vec!["T-SAV4".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(tamer.suspended, "the Tamer suspended as part of the cost");
        assert_eq!(
            tamer.stack(),
            vec!["EX10-067".to_string()],
            "the ＜Save＞ card left from under the Tamer"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved host");
        assert_eq!(
            host.stack(),
            vec![
                "T-SAVM".to_string(),
                "T-B3".to_string(),
                "T-SAV4".to_string()
            ],
            "the ＜Save＞ card became its BOTTOM digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Alliance),
            "and it gained ＜Alliance＞ for the turn"
        );
    }

    // [Your Turn]: digivolve INTO a ＜Save＞-text top + a ＜Save＞-text card under a Tamer → suspend this
    // Tamer, place the under-Tamer card under the host, grant ＜Alliance＞. Revert-proof: all three ops.
    #[test]
    fn digivolve_into_save_suspends_places_and_grants_alliance() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &SAVE_MAT, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        // The Tamer (iid 1) with a ＜Save＞-text material stored UNDER it (stack idx 0, below the top).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-SAVM", "EX10-067"]));
        g.players[0].battle.push(stack_of(2, &["T-B3", "T-SAV4"])); // digivolved INTO a ＜Save＞-text top
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![
            0, 1,
        ]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends this Tamer (cost), got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::PlaceUnderTamerStackCardUnderDigimon {
                            card,
                            dest_host: 2,
                            bottom: true,
                            ..
                        } if card.host() == 1
                    )),
                    "places the under-Tamer ＜Save＞ card under the host, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::GrantKeyword {
                            keyword: Kw::Alliance,
                            ..
                        }
                    )),
                    "grants the host ＜Alliance＞, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [Your Turn] negative: digivolve into a NON-＜Save＞ top → nothing (revert-proof text gate).
    #[test]
    fn digivolve_into_non_save_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &SAVE_MAT, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-SAVM", "EX10-067"]));
        g.players[0].battle.push(stack_of(2, &["T-B3", "T-PL4"])); // NON-＜Save＞ top
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [Your Turn] negative: ＜Save＞-text top but NO ＜Save＞ card under a Tamer → the clause is skipped
    // (the Tamer is NOT suspended for no value; revert-proof for the empty-candidate skip).
    #[test]
    fn no_under_tamer_save_card_does_not_suspend() {
        let reg = Registry::new(vec![&CARD, &SAVE4, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-067"])); // Tamer with nothing under it
        g.players[0].battle.push(stack_of(2, &["T-B3", "T-SAV4"])); // ＜Save＞ top
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(matches!(
            CARD.effects[1].test_run(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["EX10-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-067")),
            "the Tamer played from security for free"
        );
    }
}
